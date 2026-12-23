use rustfft::{num_complex::Complex, FftPlanner};

pub struct ComplexSpectrogram {
    pub data: Vec<Vec<Complex<f32>>>,
    pub time: Vec<f32>,
    pub dt: f32,
    pub frequencies: Vec<f32>,
    pub sample_rate: usize,
    pub bin_size: usize,
}

impl ComplexSpectrogram {
    pub fn new(
        sound: &[Complex<f32>],
        bin_size: usize,
        bin_overlap: usize,
        sample_rate: usize,
        window: &[f32],
    ) -> Self {
        let step_size = bin_size - bin_overlap;
        let total_steps = (sound.len() - bin_size) / step_size + 1;

        let mut fft_planner = FftPlanner::new();
        let fft_plan = fft_planner.plan_fft_forward(bin_size);

        let mut scratch: Vec<Complex<f32>> =
            vec![Complex { re: 0.0, im: 0.0 }; fft_plan.get_inplace_scratch_len()];

        let mut data: Vec<Vec<Complex<f32>>> = vec![vec![]; total_steps];
        let mut time: Vec<f32> = vec![0.0; total_steps];
        let mut frequencies: Vec<f32> = vec![0.0; bin_size / 2];

        for i in 0..total_steps {
            let sample = step_size * i;
            let mut buffer = sound[sample..(bin_size + sample)].to_vec();

            for j in 0..bin_size {
                buffer[j] *= window[j];
            }

            fft_plan.process_with_scratch(&mut buffer, &mut scratch);

            data[i] = buffer.clone();

            time[i] = sample as f32 / sample_rate as f32;
        }

        for i in 0..bin_size / 2 {
            frequencies[i] = sample_rate as f32 * i as f32 / (bin_size as f32 - 1.0);
        }

        let dt = step_size as f32 / sample_rate as f32;

        Self {
            data,
            time,
            dt,
            frequencies,
            sample_rate,
            bin_size,
        }
    }
}

fn amp(c: Complex<f32>) -> f32 {
    return (c.re.powi(2) + c.im.powi(2)).powf(0.5);
}

pub struct ReassignedBin {
    frequency: f32,
    time: f32,
    amp: f32,
}

pub struct Reassigned {
    pub sound_data: Vec<f32>,
    cfg: crate::arguments::SpectrogramCfg,
}

impl Reassigned {
    pub fn new(sound_data: Vec<f32>, cfg: crate::arguments::SpectrogramCfg) -> Self {
        return Self { sound_data, cfg };
    }
}

impl crate::ToNotes for Reassigned {
    fn to_notes(&self, c_cfg: &crate::ConvertCfg) -> crate::MidiFile {
        let mut note_data: crate::MidiFile = vec![vec![]; c_cfg.tracks];

        let bins = self.cfg.bins;
        let overlap = (bins as f32 * self.cfg.overlap) as usize;

        let win = crate::windows::hann(bins);
        let win_t = crate::windows::hann_t(bins, bins as f32 / c_cfg.samplerate as f32);
        let win_d = crate::windows::hann_d(bins);

        let complex_sound = super::fft::f32_vec_to_complex(&self.sound_data);

        let spec = ComplexSpectrogram::new(&complex_sound, bins, overlap, c_cfg.samplerate, &win);
        let spec_t =
            ComplexSpectrogram::new(&complex_sound, bins, overlap, c_cfg.samplerate, &win_t);
        let spec_d =
            ComplexSpectrogram::new(&complex_sound, bins, overlap, c_cfg.samplerate, &win_d);

        let mut reass_points = Vec::with_capacity(spec.data.len() * spec.data[0].len());

        for t in 0..spec.data.len() {
            let time = t as f32 / c_cfg.samplerate as f32 * (bins - overlap) as f32;
            for f in 0..spec.data[0].len() / 2 {
                let freq = spec.frequencies[f];

                let f_r = freq
                    - (spec_d.data[t][f] / spec.data[t][f]).im
                        * (c_cfg.samplerate as f32 / (3.14159265 * 2.0));
                let t_r = time + (spec_t.data[t][f] / spec.data[t][f]).re;
                reass_points.push(ReassignedBin {
                    frequency: f_r,
                    time: t_r,
                    amp: amp(spec.data[t][f]).powf(0.5),
                });
            }
        }

        let max_amp = reass_points
            .iter()
            .map(|x| x.amp)
            .reduce(|acc, x| if x > acc { x } else { acc })
            .unwrap();

        reass_points.sort_unstable_by_key(|p| (p.time * c_cfg.ppqn as f32) as usize);

        let mut prev_track = vec![usize::MAX; 128];
        for point in reass_points {
            if point.frequency < crate::mid::piano_key_to_frequency(0)
                || point.frequency > crate::mid::piano_key_to_frequency(127)
            {
                continue;
            }
            let note = crate::mid::frequency_to_piano_key(point.frequency);

            if point.time < 0.0
                || point.time > self.sound_data.len() as f32 / c_cfg.samplerate as f32
            {
                continue;
            }
            let time =
                crate::mid::time_to_tick(point.time, c_cfg.ppqn as f32, c_cfg.bpm as f32) as usize;
            let vel = point.amp / max_amp * 127.99;
            let track = crate::mid::vel_to_track(vel, c_cfg.tracks);
            if vel < 1.0 {
                continue;
            }
            note_data[track].push(crate::Note {
                note,
                vel: vel as u8,
                channel: c_cfg.channel,
                time,
            });
            if prev_track[note as usize] <= c_cfg.tracks {
                note_data[prev_track[note as usize]].push(crate::Note {
                    note,
                    vel: 0,
                    channel: c_cfg.channel,
                    time: time - 1,
                });
            }

            prev_track[note as usize] = track;
        }
        for note in 0..128 {
            if prev_track[note] <= c_cfg.tracks {
                note_data[prev_track[note]].push(crate::Note {
                    note: note as u8,
                    vel: 0,
                    channel: c_cfg.channel,
                    time: 1,
                });
            }
        }

        return note_data;
    }
}