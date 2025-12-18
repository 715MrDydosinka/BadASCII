#![allow(unused_imports)]
#![allow(unused_variables)]

use std::{io::stdin, sync::{atomic::{AtomicBool, Ordering}, Arc}, thread};

use video::Video;

mod midi;
mod video;

fn main(){

    let pause: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));

    let music_pause = Arc::clone(&pause);
    let video_pause = Arc::clone(&pause);

    let pauser_clone = Arc::clone(&pause);

    //Play music
    let music = thread::spawn(move || {
        midi::play_midi();
    });

    //Play video
    let video = thread::spawn(move || {
        let mut video = video::Video::new();
        
        video.set_current_frame(1);
        video.set_duration(220);
        //video.set_duration(60);
        video.set_frame_count(6572);
        video.calculate_delay();

        let _ = video.start(video_pause);
    });

    let input_handler = thread::spawn(move || {
        loop {
            let mut input = String::new();
            stdin().read_line(&mut input).expect("Failed to read line");
            pauser_clone.store(!pauser_clone.load(Ordering::SeqCst), Ordering::SeqCst);
        };
    });

    pause.store(false, Ordering::SeqCst);

    let _ = video.join().unwrap();
    let _ = music.join().unwrap();
    println!("Exiting");

}
