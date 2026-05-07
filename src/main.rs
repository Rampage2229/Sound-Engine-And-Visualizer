mod audio_engine;
pub mod fft;

use std::thread;
use claxon::metadata::StreamInfo;
//Initialize host
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};    
use cpal::{Data, FromSample, Sample, SampleFormat, StreamConfig};


use audio_engine::start_engine;
use std::sync::mpsc;
use ratatui;


const BUFFER_SIZE:u32 = 2u32.pow(12);

fn main(){

    let mut reader = claxon::FlacReader::open("testsamples/test.flac").expect("Couldn't open test");

    { //Read sime file things
        let tags = ["TITLE", "ARTIST", "ALBUM", "YEAR", "SAMPLE RATE", "MEDIA"];
        for key in tags{ 
            let iter = reader.get_tag(key);
            //println!("{key}: ");
            for s in iter{
                //println!("{s}");
            }
        }
    }
    //Gather info
    let info = reader.streaminfo();
    let sample_rate = info.sample_rate;

    let host = cpal::default_host();
    let device = host.default_output_device().expect("Error finding output devices");

    let (tx, rx) = mpsc::channel::<Vec<i32>>();
    let config = device.default_output_config().unwrap();


    let buffer_size:u32 = match config.buffer_size(){ //Check buffer
        cpal::SupportedBufferSize::Range{min: min, max: max} => {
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
        Other => {
            println!("Error finding the buffer size for the device! Defaulting to {BUFFER_SIZE}...");
            BUFFER_SIZE
        },
    };
    
    let _stream = audio_engine::start_engine(rx, info, device); //Start audio engine

    let mut samples_iter = reader.samples();
    let device_sample_rate = config.sample_rate() as i64;
    let mut stream_sample_rate = info.sample_rate as i64;

    if stream_sample_rate == 0 { //Check if we should interpolate
        stream_sample_rate = device_sample_rate;
    }
    let mut interpolate = false;
    if stream_sample_rate != device_sample_rate{
        println!("Missmatch config between file ample rate ({stream_sample_rate}) and device sample rate ({device_sample_rate}).");
        println!("Attempting to fix via interpolation");
        interpolate = true;
    }


    //Main loop
    let mut last:i32 = 0;
    let mut r: i64 = 0;
    
    loop{
        
        if !interpolate{
            let mut fft = Vec::new();
            let mut chunk: Vec<i32> = Vec::new();
            for i in 0..buffer_size{
                if let Some(Ok(s)) = samples_iter.next() {
                    chunk.push(s);
                    fft.push(s);
                } else {
                    break; // End of file
                }
            }
            //Compute DFT of chunk
            tx.send(chunk).unwrap();
            
        }
        
        if interpolate {
            let mut chunk: Vec<i32> = Vec::new();
            for i in 0..(buffer_size) {
                if let Some(Ok(s)) = samples_iter.next() {
                    while (i as i64 * device_sample_rate > r * stream_sample_rate) {
                        let k = (s as i64 - last as i64) * (i as i64 * device_sample_rate - r * stream_sample_rate) / device_sample_rate;
                        let k = k as i32 + last;
                        chunk.push(k);
                        r += 1;
                        last = k;
                    }
                } 
                else {
                    break; // End of file
                }
                
            }

            

            tx.send(chunk).unwrap();
            r = r % (buffer_size as i64 * device_sample_rate as i64 / stream_sample_rate as i64);
            r = -r;
            
        
        }
        
    }
    println!("Waiting for playback to finish...");
    while rx.try_recv().is_ok() || !tx.send(vec![]).is_err() {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

}





use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{prelude::*, widgets::*};
use std::{io::{stdout, Result}, time::{Duration, Instant}};


fn print_plot(rx: mpsc::Receiver<Vec<i32>>) -> Result<()>{
    enable_raw_mode()?; // Prevents characters from being printed to screen
    stdout().execute(EnterAlternateScreen)?; // Opens a "new tab" so we don't mess up history
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let tick_rate = Duration::from_millis(100);
    let mut last_data = vec![0];
    loop{
        let data = (rx.try_recv().unwrap_or(last_data));
        last_data = data.clone();
        let fft_data: Vec<(f64, f64)> = fft::create_fft({
            let mut v = vec![];
            for (i, val) in data.iter().enumerate(){
                if i % 2 == 0{
                    v.push(*val  * 100 / BUFFER_SIZE as i32)
                }
            }
            v
        })

            .iter()
            .enumerate()
            .map(|(i, &mag)| {
                ((1.0+i as f64).log(2.0) as f64, mag as f64 * (10.0 + (1.0 + i as f64).log(2.0)) as f64) 
            })
            .collect(); 

    // --- Main Loop ---
        terminal.draw(|f| {
            let chunks = Layout::default()
                .constraints([Constraint::Percentage(100)])
                .split(f.size());
            let dataset = Dataset::default()
                .name("Spectrum")
                .marker(symbols::Marker::Braille)
                .graph_type(GraphType::Line) // Use Line for a smooth wave, or Scatter for points
                .style(Style::default().fg(Color::Cyan))
                .data(&fft_data);

            // 2. Define the Chart
            let chart = Chart::new(vec![dataset])
                .block(Block::default().title("").borders(Borders::ALL))
                .x_axis(
                    Axis::default()
                        .title("")
                        .style(Style::default().fg(Color::Gray))
                        .bounds([1.0, ((fft_data.len() as f64).log(2.0)) - 1.0 as f64]) // From 0 to max bins
                )
                .y_axis(
                    Axis::default()
                        .title("")
                        .style(Style::default().fg(Color::Gray))
                        .bounds([0.0, 1500.0]) // Adjust this based on your FFT's max magnitude
                );

            f.render_widget(chart, chunks[0]);
            })?;
        if event::poll(Duration::from_millis(1))? {
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') { panic!(); }
        }
        }
    }
    
    Ok(())
}

