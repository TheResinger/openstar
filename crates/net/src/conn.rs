//! One game TCP connection (login or realm) over the wire codec.
//!
//! Framing, envelopes and the cipher are `openstar_wire`'s
//! (`spec/protocol/_MACHINERY.md` section 3, `_CIPHER.md`): every C2S
//! application message is sealed for the connection's state
//! ([`openstar_protocol::wire::envelope::seal_c2s_frame`]: `0x0244{m}` before the world,
//! `0x0244{0x038C{m}}` in it), every S2C frame is opened from the
//! connection's envelope (`0x0076` on the login connection, `0x03DC` on a
//! realm connection) and decoded into an [`AnyMessage`]. The transport base
//! ids 0-2 travel bare in both directions and are handled here
//! (`spec/protocol/_TRANSPORT-PING.md`).

use openstar_protocol::wire::{
    envelope, frame, route, route::ConnState, AnyMessage, DecodeError, FrameCipher,
    InboundPregameEnvelope, InboundWorldEnvelope, InnerFrame, Message, Ping, Pong,
};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// The client pings at most every 500 ms, and only once the previous ping
/// was answered (`FUN_140332dd0`).
const PING_INTERVAL: Duration = Duration::from_millis(500);
/// Ping indices run 0..19 (`_TRANSPORT-PING.md`).
const PING_SLOTS: u8 = 20;

/// One received S2C application message.
#[derive(Debug)]
pub(crate) enum Incoming {
    Message(Box<AnyMessage>),
    /// A frame that opened but whose payload the codec could not decode
    /// (an opcode the spec does not cover yet, or a layout that disagrees).
    Undecoded { opcode: u16, payload: Vec<u8>, error: DecodeError },
}

/// `S` is the socket: a `TcpStream` with a read timeout, or an in-memory
/// stream in tests. A read that times out (`WouldBlock` / `TimedOut`) means
/// "nothing yet".
pub(crate) struct Conn<S = TcpStream> {
    stream: S,
    buf: Vec<u8>,
    cipher: FrameCipher,
    pub state: ConnState,
    ping_next: u8,
    ping_waiting: bool,
    ping_last: Option<Instant>,
}

impl<S: Read + Write> Conn<S> {
    /// A connection under the startup cipher (`_CIPHER.md`: the login
    /// connection keeps it; a realm connection uses it up to 0x058F).
    pub fn new(stream: S, state: ConnState) -> Self {
        Conn {
            stream,
            buf: Vec::with_capacity(16 * 1024),
            cipher: FrameCipher::startup(),
            state,
            ping_next: 0,
            ping_waiting: false,
            ping_last: None,
        }
    }

    #[cfg(test)]
    pub fn stream_mut(&mut self) -> &mut S {
        &mut self.stream
    }

    /// Switch to another cipher (the session rekey right after 0x058F).
    pub fn rekey(&mut self, cipher: FrameCipher) {
        self.cipher = cipher;
    }

    pub fn send<M: Message>(&mut self, msg: &M) -> anyhow::Result<()> {
        self.send_frame(InnerFrame::from_message(msg)?)
    }

    /// Seal and send a plaintext application frame for the current state.
    pub fn send_frame(&mut self, app: InnerFrame) -> anyhow::Result<()> {
        let opcode = app.opcode()?;
        let bytes = envelope::seal_c2s_frame(&self.cipher, self.state, app)?;
        self.stream.write_all(&bytes)?;
        log::trace!("-> 0x{opcode:04X} in {:?} ({} bytes on the wire)", self.state, bytes.len());
        Ok(())
    }

    /// Send a transport ping when one is due: 500 ms after the last one and
    /// once it has been answered. A server that never answers gets one ping,
    /// as from the client.
    pub fn ping_if_due(&mut self) -> anyhow::Result<()> {
        if self.ping_waiting || self.ping_last.is_some_and(|t| t.elapsed() < PING_INTERVAL) {
            return Ok(());
        }
        let index = self.ping_next;
        self.send(&Ping { index })?;
        self.ping_next = (index + 1) % PING_SLOTS;
        self.ping_waiting = true;
        self.ping_last = Some(Instant::now());
        Ok(())
    }

    /// The next S2C message: from the buffer, or after one socket read (which
    /// waits up to the socket's read timeout). `Ok(None)`: nothing yet.
    pub fn poll(&mut self) -> anyhow::Result<Option<Incoming>> {
        loop {
            if let Some(m) = self.take()? {
                return Ok(Some(m));
            }
            if !self.fill()? {
                return Ok(None);
            }
        }
    }

    /// Read once into the buffer. `Ok(false)`: the read timed out.
    fn fill(&mut self) -> anyhow::Result<bool> {
        let mut chunk = [0u8; 16 * 1024];
        match self.stream.read(&mut chunk) {
            Ok(0) => Err(std::io::Error::new(ErrorKind::UnexpectedEof, "connection closed").into()),
            Ok(n) => {
                self.buf.extend_from_slice(&chunk[..n]);
                Ok(true)
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => Ok(false),
            Err(e) => Err(e.into()),
        }
    }

    /// Open and decode the next complete frame in the buffer, answering and
    /// dropping transport messages.
    fn take(&mut self) -> anyhow::Result<Option<Incoming>> {
        loop {
            // A bad size word means the stream is out of step: give up on it.
            let Some(outer) = frame::parse_frame(&self.buf)? else { return Ok(None) };
            let consumed = outer.len;
            let (opcode, payload) = match envelope::open_s2c(&self.cipher, self.state, &self.buf) {
                Ok(Some(o)) => (o.opcode(), o.payload().to_vec()),
                Ok(None) => return Ok(None),
                Err(e) => {
                    // The router refuses it in this state or envelope. Open it
                    // anyway so the client still sees what the server sent.
                    let opened = open_lenient(&self.cipher, outer.opcode, outer.payload);
                    match opened {
                        Ok((op, p)) => {
                            log::debug!("0x{op:04X} outside the router's rules in {:?}: {e}", self.state);
                            (op, p)
                        }
                        Err(open_err) => {
                            log::warn!(
                                "frame 0x{:04X} ({consumed} bytes) did not open in {:?}: {e}; {open_err}",
                                outer.opcode,
                                self.state
                            );
                            self.buf.drain(..consumed);
                            continue;
                        }
                    }
                }
            };
            self.buf.drain(..consumed);
            let msg = match AnyMessage::decode(opcode, &payload) {
                Ok(m) => m,
                Err(error) => match zero_padded(opcode, &payload, &error) {
                    Some(m) => m,
                    None => return Ok(Some(Incoming::Undecoded { opcode, payload, error })),
                },
            };
            match &msg {
                AnyMessage::Ping(p) => {
                    self.send(&Pong { index: p.index })?;
                    continue;
                }
                AnyMessage::Pong(p) => {
                    let expected = (self.ping_next + PING_SLOTS - 1) % PING_SLOTS;
                    if p.index == expected {
                        self.ping_waiting = false;
                    }
                    continue;
                }
                AnyMessage::NoOp(_) => continue,
                _ => {}
            }
            if let Some(next) = route::route(opcode).and_then(|r| r.next_state) {
                if next != self.state {
                    log::debug!("0x{opcode:04X}: connection {:?} -> {next:?}", self.state);
                    self.state = next;
                }
            }
            return Ok(Some(Incoming::Message(Box::new(msg))));
        }
    }
}

/// Open an S2C frame without the router's checks: decrypt the envelope's
/// inner frame, or take a bare frame as it is.
fn open_lenient(
    cipher: &FrameCipher,
    outer_opcode: u16,
    outer_payload: &[u8],
) -> Result<(u16, Vec<u8>), DecodeError> {
    let mut inner = match outer_opcode {
        envelope::S2C_PREGAME => frame::decode_payload::<InboundPregameEnvelope>(outer_payload)?.frame,
        envelope::S2C_WORLD => frame::decode_payload::<InboundWorldEnvelope>(outer_payload)?.frame,
        op => return Ok((op, outer_payload.to_vec())),
    };
    inner.open(cipher);
    let f = inner.frame()?;
    Ok((f.opcode, f.payload.to_vec()))
}

/// Seal an S2C message as a server would, for tests.
#[cfg(test)]
pub(crate) fn server_frame<M: Message>(cipher: &FrameCipher, state: ConnState, msg: &M) -> Vec<u8> {
    envelope::seal_s2c(cipher, state, msg).expect("seal test frame")
}

/// A message that decoded whole but was followed by whole zero bytes: the test server pads some 0x0638
/// UnitCommands with one (docs/SERVER_BUG_UNIT_CLOCK.md). The message without them, or `None` when the tail is
/// anything else.
fn zero_padded(opcode: u16, payload: &[u8], error: &DecodeError) -> Option<AnyMessage> {
    let DecodeError::TrailingData { bits } = *error else { return None };
    let pad = bits / 8;
    let (body, tail) = payload.split_at(payload.len().checked_sub(pad)?);
    if tail.iter().any(|&b| b != 0) {
        return None;
    }
    let m = AnyMessage::decode(opcode, body).ok()?;
    log::debug!("0x{opcode:04X}: {pad} zero byte(s) after the message, ignored");
    Some(m)
}

#[cfg(test)]
mod padding_tests {
    use super::*;

    /// A 0x0638 the test server sent with one zero byte after its last command (SetTime, SetPosition,
    /// SetVelocity: 264 bits in 34 bytes).
    const PADDED: &str = "13000020d7303a000c701ca30320c8ac9e874888a988331a898ba301ca4662568d00";

    fn bytes(hex: &str) -> Vec<u8> {
        (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn a_zero_padded_message_decodes() {
        let payload = bytes(PADDED);
        let error = AnyMessage::decode(0x0638, &payload).unwrap_err();
        let Some(AnyMessage::UnitCommands(m)) = zero_padded(0x0638, &payload, &error) else { panic!("not decoded") };
        assert_eq!((m.unit_id, m.time, m.commands.len()), (0x2000_0013, 3_813_591, 3));
    }

    #[test]
    fn a_non_zero_tail_stays_undecoded() {
        let mut payload = bytes(PADDED);
        *payload.last_mut().unwrap() = 1;
        let error = AnyMessage::decode(0x0638, &payload).unwrap_err();
        assert!(zero_padded(0x0638, &payload, &error).is_none());
    }
}
