use claxon::metadata::StreamInfo;
//Initialize host
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};    
use cpal::{Data, Sample, SampleFormat, FromSample};
use std::sync::mpsc;
use crate::{fft, utils}; 

pub fn start_engine(rx: mpsc::Receiver<Vec<i32>>, info: StreamInfo, device: cpal::Device,) -> cpal::Stream{
    let config = device.default_output_config().expect("Error finding default config");
    let mut pos = 0;
    let mut current_chunk: Vec<i32> = Vec::new();


    let (v_tx, v_rx) = mpsc::channel::<Vec<i32>>();
    let device_sample_rate = config.sample_rate() as i64;
    let stream_sample_rate = info.sample_rate as i64;
    super::thread::spawn(move || {
        let _video = super::visualizer::print_plot(v_rx, stream_sample_rate).unwrap();
    });

    


    

    let stream = device.build_output_stream(&config.into(), 
        //Data Callback,
        
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for sample in data.iter_mut(){
                if pos >= current_chunk.len() {
                    if let Ok(new_chunk) = rx.try_recv() {
                        current_chunk = fft::interpolate_sample_linear(new_chunk, device_sample_rate, stream_sample_rate);
                        v_tx.send(current_chunk.clone()).unwrap();
                    }
                    pos = 0;
                }

                
                
                let sample_int = current_chunk.get(pos).unwrap_or(&0);
                let max_val = 2.0f32.powi(info.bits_per_sample as i32 - 1); 
                let sample_f32 = *sample_int as f32 / max_val;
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

