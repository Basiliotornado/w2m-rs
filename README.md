# W2M-rs
The wav2midi scripts, rewritten in rust.

Designed to support a variety of modes, but currently only fft and filter based are implemented.


(If any of the history is wrong pls correct me)

## Modes

### > Spectrogram (2018)

The original W2M method, simply taking a spectrogram and transforming each bin into midi notes.

    options:
        -b B - Size of spectrogram in bins (Default: 4096)
        -o O - Overlap between bins (Default: 0.75)

### > Array of spectrograms (2022)

By combining multiple spectrograms into one midi, you can tune it for frequency resolution in the bass AND time resolution in the treble.

Additionally, a spectrogram with an asymmetric window is available to enhance frequencies. (Like a weak reassignment)

(rewrite of [my old script](https://github.com/Basiliotornado/Dynamic-Midi-Converter), which explains the weird settings)

    options:
        -o OVERLAP - Percentage overlap between each bin (Default 0.5)
        -m M - m for the linear equation used to calculate the minimum bin size (min = m * (128-x) + b) (Default: 32)
        -b B - b for the equation above (Default: 128)
        --mult MULT - Default bin size multiplier (Default: 36)
        --mult_diff DIFF - Number the mult increases by until bin size is above the minimum (Default: 12)
        --no-odd - Disable the odd windowed spectrogram
        --odd-amp AMP - Amplitude of the odd spectrogram (Default 0.166)

### > Filterbank + Zero cross (2025)

Every note gets its own bandpass filter, capturing the frequencies that represent it. Then, the waveform is split by every second time it crosses 0, and a note is created for each of those cycles. 

    options:
        -t TAPS - Number of taps used for the filters (Default: 16384)
        -w WIDTH - Width of the band pass. (freq +- freq * width)
                   This is floored by samplerate/taps*2 (Default: 0.03)
        -s MULT - Multiplier for cycle skipping. (cycles = note^2 / 1000) (Default: 1.0)
        -f FILT - Filter type (Default: fft)
                  Types: sinc, fft"