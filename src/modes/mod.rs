pub mod fft;
pub mod reassigned;
pub mod zero_cross;

#[derive(Debug)]
pub enum Modes {
    Multispectra = 0,
    ZeroCross = 1,
    Spectrogram = 2,
    SpecReassigned = 3,
}