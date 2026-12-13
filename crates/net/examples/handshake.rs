//! Headless handshake probe.
//!
//! Connects to the configured server (default `192.168.1.11:6600`) and prints
//! every network event until it reaches `Connected`, fails, or times out.
//!
//! Run with:
//!   cargo run -p openstar-net --example handshake
//!   cargo run -p openstar-net --example handshake -- 192.168.1.11 6600

use openstar_net::{NetEvent, ServerConfig, Status};
use std::time::{Duration, Instant};

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let mut cfg = ServerConfig::default();
    let mut args = std::env::args().skip(1);
    if let Some(host) = args.next() {
        cfg.host = host;
    }
    if let Some(port) = args.next() {
        if let Ok(p) = port.parse() {
            cfg.port = p;
        }
    }

    println!("probing {}:{} …", cfg.host, cfg.port);
    let handle = openstar_net::connect(cfg);

    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        match handle.events.recv_timeout(Duration::from_millis(250)) {
            Ok(NetEvent::Status(s)) => {
                println!("  status: {s:?}");
                match s {
                    Status::Connected | Status::Authenticated => {
                        println!("handshake OK");
                        break;
                    }
                    Status::Failed(_) => break,
                    _ => {}
                }
            }
            Ok(NetEvent::Log(l)) => println!("  log: {l}"),
            Ok(NetEvent::Characters(cs)) => println!("  characters: {}", cs.len()),
            Ok(NetEvent::ChangeWorld(cw)) => println!("  change world: {} at {:?}", cw.world_id, cw.position),
            Ok(_) => {}
            Err(_) if Instant::now() >= deadline => {
                println!("timed out");
                break;
            }
            Err(_) => {}
        }
    }
}
