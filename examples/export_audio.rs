//! Render the game's music and sound effects to WAV files, and print an
//! analysis (render time, loudness per section, clipping, loop seam).
//!
//!     cargo run --release --example export_audio -- <out_dir>
//!
//! Used by the `audio` skill: Claude can't listen, so it checks numbers.

use std::time::Instant;
use the_learning_of_rust::audio::music::{self, Song};
use the_learning_of_rust::audio::sfx::{self, Sfx};
use the_learning_of_rust::audio::synth::{SR, wav_bytes};

fn rms(s: &[f32]) -> f32 {
    (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32).sqrt()
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "audio_out".into());
    std::fs::create_dir_all(&out).expect("create out dir");

    for (song, file, sections) in [
        (
            Song::Explore,
            "music",
            &[
                ("intro", 0, 8),
                ("groove", 8, 24),
                ("theme", 24, 40),
                ("breakdown", 40, 48),
                ("drop", 48, 64),
                ("outro", 64, 72),
            ][..],
        ),
        (
            Song::Boss,
            "music_boss",
            &[
                ("pulse", 0, 4),
                ("fight", 4, 16),
                ("dread", 16, 24),
                ("fight", 24, 32),
            ][..],
        ),
        (
            Song::Fiesta,
            "music_fiesta",
            &[
                ("intro", 0, 16),
                ("trumpets", 16, 32),
                ("violins", 32, 48),
                ("tutti", 48, 60),
                ("outro", 60, 64),
            ][..],
        ),
        (
            Song::Pinata,
            "music_pinata",
            &[
                ("vamp", 0, 8),
                ("fight", 8, 16),
                ("turn", 16, 24),
                ("fight", 24, 32),
            ][..],
        ),
    ] {
        analyze(&out, song, file, sections);
    }

    for s in Sfx::ALL {
        for v in 0..s.variants() {
            let b = sfx::render(s, v);
            let name = format!(
                "{s:?}{}",
                if s.variants() > 1 {
                    format!("_{v}")
                } else {
                    String::new()
                }
            )
            .to_lowercase();
            std::fs::write(format!("{out}/sfx_{name}.wav"), wav_bytes(&b, 1)).unwrap();
            println!(
                "sfx {name:<14} {:>4} ms  rms {:>6.1} dBFS",
                b.len() * 1000 / SR as usize,
                db(rms(&b))
            );
        }
    }
    println!("wrote WAVs to {out}/");
}

fn analyze(out: &str, which: Song, file: &str, sections: &[(&str, u32, u32)]) {
    let t = Instant::now();
    let song = music::render(which, 0..which.bars());
    let bar_len = which.bar();
    let secs = song.len() as f32 / 2.0 / SR as f32;
    println!(
        "{} \"{}\": {secs:.1}s rendered in {:.2}s",
        file,
        which.title(),
        t.elapsed().as_secs_f32()
    );
    std::fs::write(format!("{out}/{file}.wav"), wav_bytes(&song, 2)).unwrap();

    // Loudness per section (L+R mono sum).
    let frame = |bar: u32| (bar as f32 * bar_len * SR as f32) as usize * 2;
    for &(name, a, b) in sections {
        let s = &song[frame(a)..frame(b).min(song.len())];
        let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        println!(
            "  {name:<10} bars {a:>2}-{b:<2}  rms {:>6.1} dBFS  peak {:>5.1} dBFS",
            db(rms(s)),
            db(peak)
        );
    }
    let clipped = song.iter().filter(|x| x.abs() > 0.88).count();
    println!(
        "  samples near full scale: {clipped} ({:.4}%)",
        clipped as f32 / song.len() as f32 * 100.0
    );

    // Stereo width: correlation of L and R (1 = mono, 0 = wide).
    let (mut lr, mut ll, mut rr) = (0.0f64, 0.0f64, 0.0f64);
    for f in song.as_chunks::<2>().0 {
        lr += (f[0] * f[1]) as f64;
        ll += (f[0] * f[0]) as f64;
        rr += (f[1] * f[1]) as f64;
    }
    println!("  L/R correlation: {:.2}", lr / (ll.sqrt() * rr.sqrt()));

    // Loop seam: the jump from the last sample to the first should be no
    // bigger than typical sample-to-sample movement.
    let n = song.len();
    let seam = ((song[0] - song[n - 2]).abs()).max((song[1] - song[n - 1]).abs());
    let typical = song
        .windows(2)
        .step_by(97)
        .map(|w| (w[1] - w[0]).abs())
        .sum::<f32>()
        / (n / 97) as f32;
    println!("  loop seam jump {seam:.4} vs typical step {typical:.4}");
}
