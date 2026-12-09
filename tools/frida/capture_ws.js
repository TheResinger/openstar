/*
 * Openstar — WildStar handshake capture.
 *
 * Hooks Winsock2 WSASend / WSARecv in WildStar64.exe and hex-dumps the first
 * bytes of every buffer, tagged with the socket's peer IP:port, so we can read
 * the real on-the-wire framing produced by PackMessageIntoStream.
 *
 * Run (after `pip install frida-tools`), with the client ALREADY at/near login:
 *   frida -n WildStar64.exe -l capture_ws.js            (attach)
 * or launch via your private-server launcher, then attach.
 *
 * Save everything you see to a file and send it back for decoding:
 *   frida -n WildStar64.exe -l capture_ws.js | tee openstar_capture.txt
 *
 * WSASend gives the client->server header (what your server must accept).
 * WSARecv buffers are filled by overlapped/IOCP completion, so this script also
 * re-dumps any pending recv buffers at each Winsock call (by then the server's
 * bytes have usually arrived) to reveal the server->client header too.
 */

'use strict';

// Route all output through send() so the Python runner reliably logs it.
function emit(s) { send(s); }

const DUMP_BYTES = 96;           // bytes to show per buffer
const ws2 = 'ws2_32.dll';

// Resolve an export across Frida versions (Frida 17 removed the old static
// Module.findExportByName).
function resolveExport(moduleName, exportName) {
  try {
    const m = Process.findModuleByName(moduleName);
    if (m) {
      const p = m.findExportByName(exportName);
      if (p) return p;
    }
  } catch (e) {}
  try {
    if (typeof Module.findGlobalExportByName === 'function') {
      return Module.findGlobalExportByName(exportName);
    }
  } catch (e) {}
  try {
    if (typeof Module.findExportByName === 'function') {
      return Module.findExportByName(moduleName, exportName);
    }
  } catch (e) {}
  return null;
}

// ---- getpeername, to label the socket --------------------------------------
const pGetPeerName = resolveExport(ws2, 'getpeername');
const getpeername = pGetPeerName
  ? new NativeFunction(pGetPeerName, 'int', ['pointer', 'pointer', 'pointer'])
  : null;

function peerOf(socket) {
  if (!getpeername) return '(no getpeername)';
  const addr = Memory.alloc(32);
  const len = Memory.alloc(4);
  len.writeInt(32);
  const r = getpeername(socket, addr, len);
  if (r !== 0) return '(unconnected)';
  const family = addr.readU16();
  if (family !== 2) return '(af=' + family + ')';      // AF_INET only
  // sockaddr_in: u16 family, u16 port(BE), u32 addr(BE)
  const portBE = addr.add(2).readU16();
  const port = ((portBE & 0xff) << 8) | ((portBE >> 8) & 0xff);
  const b = addr.add(4);
  const ip = b.readU8() + '.' + b.add(1).readU8() + '.' + b.add(2).readU8() + '.' + b.add(3).readU8();
  return ip + ':' + port;
}

function dump(label, socket, ptr, len) {
  const peer = peerOf(socket);
  const flag = peer.indexOf('192.168.1.11') === 0 ? '  <<< TARGET SERVER' : '';
  const n = Math.min(len >>> 0, DUMP_BYTES);
  let hx = '';
  try { hx = hexdump(ptr, { length: n, ansi: false, header: false }); }
  catch (e) { hx = '  <unreadable: ' + e + '>'; }
  emit('\n[' + label + '] peer=' + peer + ' len=' + (len >>> 0) + flag + '\n' + hx);
}

// WSABUF (x64): { ULONG len @0; char* buf @8 }  (size 16 w/ alignment)
function dumpWsabufs(label, socket, lpBuffers, count) {
  const c = count >>> 0;
  for (let i = 0; i < c && i < 16; i++) {
    const rec = lpBuffers.add(i * 16);
    const len = rec.readU32();
    const buf = rec.add(8).readPointer();
    if (!buf.isNull() && len > 0) dump(label + '#' + i, socket, buf, len);
  }
}

// Track posted recv buffers so we can re-dump them once filled.
const pendingRecv = [];   // { socket, buf, cap }

function flushPendingRecv() {
  for (let i = pendingRecv.length - 1; i >= 0; i--) {
    const p = pendingRecv[i];
    try {
      // If the first bytes are non-zero, assume data landed.
      if (p.buf.readU32() !== 0) {
        dump('WSARecv:filled', p.socket, p.buf, p.cap);
        pendingRecv.splice(i, 1);
      }
    } catch (e) { pendingRecv.splice(i, 1); }
  }
}

const pWSASend = resolveExport(ws2, 'WSASend');
const pWSARecv = resolveExport(ws2, 'WSARecv');

if (pWSASend) {
  Interceptor.attach(pWSASend, {
    onEnter(args) {
      flushPendingRecv();
      // WSASend(SOCKET s, LPWSABUF, dwBufferCount, ...)
      dumpWsabufs('WSASend', args[0], args[1], args[2].toInt32());
    },
  });
  emit('[+] hooked WSASend');
}

if (pWSARecv) {
  Interceptor.attach(pWSARecv, {
    onEnter(args) {
      flushPendingRecv();
      this.socket = args[0];
      this.lpBuffers = args[1];
      this.count = args[2].toInt32();
    },
    onLeave(retval) {
      // Record each posted buffer; overlapped recv fills it later.
      for (let i = 0; i < this.count && i < 16; i++) {
        const rec = this.lpBuffers.add(i * 16);
        const cap = rec.readU32();
        const buf = rec.add(8).readPointer();
        if (!buf.isNull() && cap > 0) pendingRecv.push({ socket: this.socket, buf: buf, cap: cap });
      }
    },
  });
  emit('[+] hooked WSARecv');
}

emit('[*] capture armed — reproduce the login now');
