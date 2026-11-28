use rustfft::{num_complex::Complex, FftPlanner};

pub struct ComplexSpectrogram {
    pub data: Vec<Vec<f32>>,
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

        let mut data: Vec<Vec<f32>> = vec![vec![]; total_steps];
        let mut time: Vec<f32> = vec![0.0; total_steps];
        let mut frequencies: Vec<f32> = vec![0.0; bin_size / 2];

        for i in 0..total_steps {
            let sample = step_size * i;
            let mut buffer = sound[sample..(bin_size + sample)].to_vec();

            for j in 0..bin_size {
                buffer[j] *= window[j];
            }

            fft_plan.process_with_scratch(&mut buffer, &mut scratch);

            data[i] = buffer
                .clone()
                .iter()
                .map(|num| (num.re.powf(2.0) + num.im.powf(2.0)).sqrt() / bin_size as f32)
                .collect();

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

        return note_data;
    }
}