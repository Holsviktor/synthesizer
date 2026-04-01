use crate::terminal_interface::*;
use crossterm::event::Event;

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Receiver;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};
use fundsp::prelude::*;

const BASE_A: f32 = 110.0;

pub fn synth_loop(event_receiver: Receiver<Event>) -> Option<()> {
    let host = cpal::default_host();

    let device = host.default_output_device()?;
    let config = device.default_output_config().ok()?;

    match config.sample_format() {
        cpal::SampleFormat::F32 => run::<f32>(&device, &config.into(), event_receiver).unwrap(),
        cpal::SampleFormat::I16 => run::<i16>(&device, &config.into(), event_receiver).unwrap(),
        cpal::SampleFormat::U16 => run::<u16>(&device, &config.into(), event_receiver).unwrap(),
        fmt => panic!("unsupported sample format: {fmt}"),
    }
    Some(())
}

fn run<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    event_receiver: Receiver<Event>,
) -> Result<(), anyhow::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let sample_rate = config.sample_rate as f64;
    let channels = config.channels as usize;

    let mut pressed_keys: HashSet<char> = HashSet::new();
    let mut is_alive = true;
    println!(" w e  t y u  o p\r");
    println!("a s df g h jk l ;\r");

    let mut frontend = Sequencer::new(0, 2, ReplayMode::None);
    let mut backend = frontend.backend();
    let mut get_next_audio_sample = move || backend.get_stereo();
    frontend.set_sample_rate(sample_rate);

    let err_fn = |err| eprintln!("stream error: {err}\r");

    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            write_data(data, channels, &mut get_next_audio_sample);
        },
        err_fn,
        None,
    )?;
    stream.play()?;

    let mut notes: HashMap<char, EventId> = HashMap::new();
    while is_alive {
        block_and_read_all_events(&mut pressed_keys, &event_receiver, &mut is_alive)?;

        notes.retain(|key, id| {
            if pressed_keys.contains(key) {
                true
            } else {
                frontend.edit_relative(*id, 0.5, 0.5);
                false
            }
        });

        for key in pressed_keys.drain() {
            if notes.contains_key(&key) {
                continue;
            }
            print!("{} ", key);
            let freq = match get_key_frequency(&key) {
                Some(f) => f,
                None => continue,
            };

            notes.insert(
                key,
                frontend.push_relative(
                    0.0,
                    1.0,
                    Fade::Smooth,
                    0.0,
                    0.1,
                    create_oscillator(freq),
                ),
            );

        }

        clear_screen()?;
    }

    Ok(())
}

fn write_data<T>(output: &mut [T], channels: usize, next_sample: &mut dyn FnMut() -> (f32, f32))
where
    T: SizedSample + FromSample<f32>,
{
    for frame in output.chunks_mut(channels) {
        let (left, right) = next_sample();
        for (i, sample) in frame.iter_mut().enumerate() {
            *sample = T::from_sample(if i & 1 == 0 { left } else { right });
        }
    }
}
fn note_to_frequency(semitones_from_a4: i32) -> f32 {
    BASE_A * f32::powf(2.0, semitones_from_a4 as f32 / 12.0)
}
fn get_key_frequency(button: &char) -> Option<f32> {
    match button {
        'a' => Some(note_to_frequency(3)), // C
        'w' => Some(note_to_frequency(4)),
        's' => Some(note_to_frequency(5)), // D
        'e' => Some(note_to_frequency(6)),
        'd' => Some(note_to_frequency(7)), // E
        'f' => Some(note_to_frequency(8)), // F
        't' => Some(note_to_frequency(9)),
        'g' => Some(note_to_frequency(10)), // G
        'y' => Some(note_to_frequency(11)),
        'h' => Some(note_to_frequency(12)), // A
        'u' => Some(note_to_frequency(13)),
        'j' => Some(note_to_frequency(14)), // B
        'k' => Some(note_to_frequency(15)), // C
        'o' => Some(note_to_frequency(16)),
        'l' => Some(note_to_frequency(17)), // D
        'p' => Some(note_to_frequency(18)),
        ';' => Some(note_to_frequency(19)), // E
        _ => None,
    }
}

fn create_oscillator(freq: f32) -> Box<dyn AudioUnit + 'static> {
    Box::new(
        (1.0 * (constant(freq * 1.0) >> square())) * envelope(|t: f32| (-t * 20.0).exp())
            >> highpass_hz(500.0, 1.0)
            >> pan(0.0)
            >> reverb_stereo(10.0, 0.8, 0.3),
    )
}
