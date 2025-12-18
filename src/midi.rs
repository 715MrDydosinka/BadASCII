use midly::{Smf, TrackEventKind, MidiMessage};
use std::fs::File;
use std::fs::OpenOptions;
use std::io::Read;
use std::os::unix::io::AsRawFd;
use std::thread;
use std::time::Duration;
use std::os::raw::c_int;
use nix::libc::ioctl;

const KDMKTONE: c_int = 0x4B30; // ioctl command to play a tone on the speaker

fn midi_note_to_frequency(note: u8) -> u32 {
    (440.0 * (2.0_f64).powf((note as f64 - 69.0) / 12.0)).round() as u32
}

fn play_tone(freq: u32, duration: u32) {
    let console = OpenOptions::new().write(true).open("/dev/console").unwrap();
    let fd = console.as_raw_fd();
    let arg = (duration << 16) | (1193180 / freq);
    unsafe {
        ioctl(fd, KDMKTONE as _, arg);
    }
}

pub fn play_midi() {
    let mut file = File::open("./bad_apple.mid").expect("Failed to open MIDI file");
    let mut data = Vec::new();
    file.read_to_end(&mut data).expect("Failed to read MIDI file");

    let smf = Smf::parse(&data).expect("Failed to parse MIDI file");

    for track in smf.tracks {
        for event in track.iter() {
            if let TrackEventKind::Midi { message, .. } = &event.kind {
                match message {
                    MidiMessage::NoteOn { key, vel } if *vel > 0 => {
                        let freq = midi_note_to_frequency((*key).into());
                        let duration = 200;
                        play_tone(freq, duration);
                        thread::sleep(Duration::from_millis(duration as u64));
                    }
                    MidiMessage::NoteOff { .. } => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    _ => {}
                }
            }
        }
    }
}
