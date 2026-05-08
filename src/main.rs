mod audio_engine;
pub mod fft;
pub mod visualizer;
pub mod utils;
use std::thread;
//Initialize host
use cpal::traits::{DeviceTrait, HostTrait};    
use std::sync::mpsc;


pub const BUFFER_SIZE:u32 = 2u32.pow(12);
pub const BUFFER_BOUND: u32 = 16;
fn main(){

    let mut reader = claxon::FlacReader::open("testsamples/test2.flac").expect("Couldn't open test");

    //Gather info
    let info = reader.streaminfo();

    let host = cpal::default_host();
    let device = host.default_output_device().expect("Error finding output devices");

    let (tx, rx) = mpsc::sync_channel::<Vec<i32>>(BUFFER_BOUND as usize);
    let config = device.default_output_config().unwrap();


    let buffer_size:u32 = match config.buffer_size(){ //Check buffer
        cpal::SupportedBufferSize::Range{min, max} => {
            if ((*min <= BUFFER_SIZE) && (BUFFER_SIZE <= *max)) {
                println!("Using buffer size of {BUFFER_SIZE}");
                BUFFER_SIZE
            }
            else {
                let m = *min;
                println!("Selected buffer size not compatible with device");
                println!("Defaulting to buffer size of {m}");
                m
            }
        },
        _other => {
            println!("Error finding the buffer size for the device! Defaulting to {BUFFER_SIZE}...");
            BUFFER_SIZE
        },
    };
    


    let _stream = audio_engine::start_engine(rx, info, device); //Start audio engine

    let mut samples_iter = reader.samples();



    //Main loop
    loop{
        let mut chunk: Vec<i32> = Vec::new();
        for _i in 0..buffer_size{
            if let Some(Ok(s)) = samples_iter.next() {
                chunk.push(s);
            } else {
                break; // End of file
            }
        }
        tx.send(chunk).unwrap();
    }  
}







