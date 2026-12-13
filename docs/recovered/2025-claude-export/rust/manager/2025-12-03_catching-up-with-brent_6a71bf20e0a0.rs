// WASM can generate simple synth tones directly
// No need for complex granular on EVERYTHING

pub fn generate_drone_base(frequency_hz: f32, duration_secs: f32) -> Vec<f32> {
    let sample_rate = 44100.0;
    let num_samples = (sample_rate * duration_secs) as usize;
    let mut samples = vec![0.0; num_samples];
    
    for (i, sample) in samples.iter_mut().enumerate() {
        let t = i as f32 / sample_rate;
        
        // Simple sine wave drone
        *sample = (2.0 * PI * frequency_hz * t).sin() * 0.3;
        
        // Add some harmonic richness
        *sample += (2.0 * PI * frequency_hz * 2.0 * t).sin() * 0.15;
        *sample += (2.0 * PI * frequency_hz * 3.0 * t).sin() * 0.08;
    }
    
    samples
}
