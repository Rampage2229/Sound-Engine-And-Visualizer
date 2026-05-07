use claxon::metadata::StreamInfo;
//Initialize host
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};    
use cpal::{Data, Sample, SampleFormat, FromSample};
use std::sync::mpsc;



pub fn start_engine(rx: mpsc::Receiver<Vec<i32>>, info: StreamInfo, device: cpal::Device) -> cpal::Stream{
    let config = device.default_output_config().expect("Error finding default config");
    let mut pos = 0;
    let mut current_chunk: Vec<i32> = Vec::new();


    let (v_tx, v_rx) = mpsc::channel::<Vec<i32>>();
    super::thread::spawn(|| {
        let _video = super::print_plot(v_rx).unwrap();
    });




    let stream = device.build_output_stream(&config.into(), 
        //Data Callback,
        
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for sample in data.iter_mut(){
                if pos >= current_chunk.len() {
                    if let Ok(new_chunk) = rx.try_recv() {
                        pos = 0;
                        current_chunk = new_chunk.clone();
                        v_tx.send(new_chunk).unwrap();
                        
                    }
                }

                

                let sample_int = current_chunk.get(pos).unwrap_or(&0);
                let sample_f32 = *sample_int as f32 / (2f32.powi(info.bits_per_sample as i32) - 1.0);
                *sample = sample_f32;
                pos += 1;
            }
        
        }
        , 

        |err| eprintln!("Stream error: {}", err)
        ,
        None).unwrap();
        stream.play().expect("Failed to play stream");
        stream




}

