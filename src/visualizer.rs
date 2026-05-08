

use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{prelude::*, widgets::*};
use std::{io::{stdout, Result}, time::{Duration, Instant}};


pub fn print_plot(rx: super::mpsc::Receiver<Vec<i32>>, sample_rate: i64) -> Result<()>{
    for i in 0..100{
        println!("");
    }
    enable_raw_mode()?; // Prevents characters from being printed to screen
    stdout().execute(EnterAlternateScreen)?; // Opens a "new tab" so we don't mess up history
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut last_data = vec![0];
    loop{
        let data = (rx.try_recv().unwrap_or(last_data));
        last_data = data.clone();
        let n = data.len();
        let fft_data: Vec<(f64, f64)> = super::fft::create_fft({
            let mut v = vec![];
            for (i, val) in data.iter().enumerate(){
                if i % 2 == 0{
                    v.push(*val  as i32);
                }
            }
            v
        })

            .iter()
            .enumerate()
            .map(|(i, &mag)| {
                ((((i * sample_rate as usize / n ) as f64).max(20.0)).log10(), ((mag as f64).log10() * 100.0).max(0.0))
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
                        .bounds([1.3, 4.2]) // From 0 to max bins
                )
                .y_axis(
                    Axis::default()
                        .title("")
                        .style(Style::default().fg(Color::Gray))
                        .bounds([-12.0, 1000.0]) // Adjust this based on your FFT's max magnitude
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

