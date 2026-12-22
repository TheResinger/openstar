//! Read every sound bank of an install to its last object and decode its media.
//!
//! Usage: cargo run --release -p openstar-audio --example check_media -- <Patch dir> [<one in n media>]
//!
//! With `<n>`, only every n-th media file is decoded (whole). Runs on half of the machine's threads.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use openstar_audio::bank::Bank;
use openstar_audio::decoder::{Decoder, Media};
use openstar_audio::{AudioFiles, Codebooks, VfsAudioFiles};
use openstar_vfs::FileSystem;

#[derive(Default)]
struct Totals {
    objects: usize,
    bad_objects: usize,
    /// Media decoded to the length their header gives, by codec tag.
    good: [usize; 2],
    seconds: f64,
    /// In a bank only as the start of a streamed file.
    prefetches: usize,
    short: Vec<String>,
    failed: Vec<String>,
}

impl Totals {
    fn decode(&mut self, name: String, media: Media, streamed_too: bool, codebooks: &Codebooks) {
        let vorbis = media.bytes().get(20) == Some(&0xff);
        let run = || {
            let mut decoder = Decoder::new(media, Some(codebooks))?;
            let (mut out, mut samples, mut peak) = (Vec::new(), 0, 0f32);
            while decoder.decode(&mut out)? {
                samples += out.len();
                peak = out.iter().fold(peak, |p, v| p.max(v.abs()));
                out.clear();
            }
            let frames = (samples / decoder.channels()) as u64;
            Ok::<_, openstar_audio::AudioError>((frames, decoder.total_frames(), decoder.sample_rate(), peak))
        };
        match run() {
            Ok((_, _, _, peak)) if !peak.is_finite() || peak > 4.0 => self.failed.push(format!("{name}: peak {peak}")),
            Ok((frames, total, rate, _)) => {
                self.seconds += frames as f64 / f64::from(rate);
                if frames == total {
                    self.good[usize::from(vorbis)] += 1;
                } else if streamed_too && frames < total {
                    self.prefetches += 1;
                } else {
                    self.short.push(format!("{name}: {frames} of {total} frames"));
                }
            }
            Err(e) => self.failed.push(format!("{name}: {e}")),
        }
    }
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("usage: check_media <Patch dir> [<one in n media>]");
    let every: usize = args.next().map_or(1, |n| n.parse().expect("a number"));

    let start = std::time::Instant::now();
    let exe = Codebooks::find_exe(dir.as_ref()).expect("WildStar64.exe");
    let codebooks = Codebooks::from_exe(&std::fs::read(&exe).expect("read the executable")).expect("codebooks");
    let files = VfsAudioFiles::new(Arc::new(FileSystem::mount(&dir).expect("mount")));
    // Banks first: they are the biggest pieces of work.
    let mut work: Vec<(bool, u32)> = files.bank_ids().map(|id| (true, id)).collect();
    let mut loose: Vec<u32> = files.media_ids().collect();
    loose.sort_unstable();
    work.extend(loose.into_iter().step_by(every).map(|id| (false, id)));

    let (next, totals) = (AtomicUsize::new(0), Mutex::new(Totals::default()));
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).max(1);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut mine = Totals::default();
                while let Some(&(is_bank, id)) = work.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if !is_bank {
                        let Some(bytes) = files.media(id) else { continue };
                        mine.decode(format!("{id}.wem"), Media::whole(bytes), false, &codebooks);
                        continue;
                    }
                    let Some(bytes) = files.bank(id).map(Arc::new) else { continue };
                    match Bank::parse(&bytes) {
                        Ok(bank) => {
                            mine.objects += bank.objects.len();
                            mine.bad_objects += bank.bad_objects;
                            let mut media: Vec<_> = bank.media.into_iter().collect();
                            media.sort_unstable_by_key(|(id, _)| *id);
                            for (media_id, range) in media.into_iter().step_by(every) {
                                let Some(media) = Media::new(Arc::clone(&bytes), range) else { continue };
                                let streamed_too = files.media(media_id).is_some();
                                mine.decode(format!("bank {id} media {media_id}"), media, streamed_too, &codebooks);
                            }
                        }
                        Err(e) => mine.failed.push(format!("bank {id}: {e}")),
                    }
                }
                let mut all = totals.lock().expect("totals");
                all.objects += mine.objects;
                all.bad_objects += mine.bad_objects;
                all.good[0] += mine.good[0];
                all.good[1] += mine.good[1];
                all.seconds += mine.seconds;
                all.prefetches += mine.prefetches;
                all.short.append(&mut mine.short);
                all.failed.append(&mut mine.failed);
            });
        }
    });

    let t = totals.into_inner().expect("totals");
    println!("{} objects read, {} not", t.objects, t.bad_objects);
    println!("{} ADPCM and {} Vorbis media decoded, {:.1} h of sound", t.good[0], t.good[1], t.seconds / 3600.0);
    println!("{} starts of streamed files in banks", t.prefetches);
    for (what, list) in [("shorter than their header", &t.short), ("failed", &t.failed)] {
        println!("{} {what}", list.len());
        for line in list.iter().take(8) {
            println!("    {line}");
        }
    }
    println!("{:.1} s on {threads} threads", start.elapsed().as_secs_f32());
}
