use std::{io::{self, Write}, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, thread::{self, panicking}, time::Duration};
mod frames;
pub use frames::FRAMES;

#[derive(Default)]
pub struct Video{
    duration: usize,
    current_frame: Arc<Mutex<usize>>,
    frame_delay: Arc<Mutex<f64>>,
    frames_count: Arc<Mutex<usize>>,
    skipped_frames: Arc<Mutex<usize>>,
    is_frame_drawing: Arc<AtomicBool>,

}

impl Video {
    pub fn new() -> Self {
        Self { 
            ..Default::default()
        }
    }

    pub fn set_duration(&mut self, duration: usize) {
        self.duration = duration;
    }

    pub fn set_current_frame(&mut self, current_frame: usize) {
        *self.current_frame.lock().unwrap() = current_frame;
    }

    pub fn set_delay(&mut self, delay: f64) {
        *self.frame_delay.lock().unwrap() = delay * 1000.0;
    }

    pub fn set_frame_count(&mut self, count: usize) {
        *self.frames_count.lock().unwrap() = FRAMES.len();
    }
    
    //pub fn calculate_frames_count(&mut self) {
    //    print!("{}", FRAMES.len());
    //    self.set_frame_count(FRAMES.len());
    //}

    pub fn calculate_delay(&mut self) {
        let fc = *self.frames_count.lock().unwrap();
        let res: f64 = (self.duration) as f64 / (fc) as f64;
        self.set_delay(res);
    }

    pub fn start(&mut self, pause: Arc<AtomicBool>) -> Result<(), ()>{

        let shared_bool_clone = Arc::clone(&self.is_frame_drawing);
        let current_frame_clone = Arc::clone(&self.current_frame);
        let frame_delay_clone   = Arc::clone(&self.frame_delay);
        let frames_count_clone  = Arc::clone(&self.frames_count);
        let skipped_frames_clone = Arc::clone(&self.skipped_frames);

        let timer_pause = Arc::clone(&pause);

        let timer = thread::spawn(move || {

            while *current_frame_clone.lock().unwrap() < *frames_count_clone.lock().unwrap() {
                if timer_pause.load(Ordering::SeqCst) { continue; }
                shared_bool_clone.store(true, Ordering::SeqCst);
                let delay: u64 = *frame_delay_clone.lock().unwrap() as u64;
                thread::sleep(Duration::from_millis(delay));
                if shared_bool_clone.load(Ordering::SeqCst) { *skipped_frames_clone.lock().unwrap() += 1; }
                *current_frame_clone.lock().unwrap() += 1;

            };
            println!("Timer commited suicide")
        });

        while *self.current_frame.lock().unwrap() < *self.frames_count.lock().unwrap() {
            if pause.load(Ordering::SeqCst) || !self.is_frame_drawing.load(Ordering::SeqCst) { continue; }

            print!("\x1B[{};{}H{}", 1, 1, FRAMES[*self.current_frame.lock().unwrap()]);
            println!("Delay: {}ms; Frame: {}/{}; Skipped: {}", *self.frame_delay.lock().unwrap() as u64, *self.current_frame.lock().unwrap(), *self.frames_count.lock().unwrap(), *self.skipped_frames.lock().unwrap());

            self.is_frame_drawing.store(false, Ordering::SeqCst);
        }

        let _ = timer.join().unwrap();
        println!("Timer killed");

        Ok(())
    }
}
