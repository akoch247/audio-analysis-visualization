# audio-analysis-visualization
## Overview

We are planning to use Fourier Transform to deconstruct an audio signal into its frequency components and then represent that as a spectrogram with a GUI component to make the program interactive.


## Fourier Transform

Any complex waveform (such as an audio recording) is a synthesis of multiple frequencies. Almost anything that produces sound creates harmonics, complicating simple waveforms, and the very complex environment of the real world creates phase interference and means that any recorded sound contains many, many sine waves. Fourier transforms allow those sine waves to be determined from a complex waveform over an extremely short period of time. When this calculation is done many times over the course of an audio file, it allows us to process frequencies individually, and then reconstruct the audio file. Examples of this are only returning certain frequencies, like those over 200 Hz, or applying delay only to the top 10 most common frequencies in a waveform. In this video, Sebastian Lague employs a Fourier transform to do exactly this, returning only the top 5 frequencies, then the top 500, etc. There are many options beyond that, though, such as common audio effects like EQ, compression (on individual frequencies, too), noise gating each individual frequency (only adding it to the reconstruction if it passes a certain threshold of volume) to reduce background noise, and much more!

## Fourier Crate

We are going to implement the Fourier Transform using a pre-existing crate in Rust. Currently, we’re planning to use the [fourier crate](https://docs.rs/fourier/latest/fourier/) or the [fft crate](https://docs.rs/rustfft/latest/rustfft/) depending on which we prefer to complete the project.

## Spectrogram

A spectrogram is a visual representation of music. They display the frequency of sound waves of the given sound. On a spectrogram, the y axis represents the time in seconds, and the x axis represents the frequency in Hz. There is often a third dimension that represents the intensity of the frequency that is indicated by color. 
With this information in mind, the data can be extracted via the Fast Fourier Transform which is a mathematical tool used to decompose a signal into frequency components. It allows data captured in the time domain to be displayed in the frequency domain. The vertical axis will still be the amplitude, but is now plotted against the frequency domain as opposed to the time domain. The final result of the program will look like this: 

![Alt text](https://i.sstatic.net/IL41e.png)

## GUI

To facilitate user interaction with the program, there will be a GUI in the form of an effects pedal, with knobs or sliders to control various parameters, such as low-pass filter or cutoff. In music production, a low-pass filter removes frequencies above a given frequency, resulting in a bass-heavy sound. The point at which the frequencies are removed is called the cutoff frequency, and this can be modified to change the resulting sound. The existence of both a low-pass and high-pass filter is called a bandpass filter, which only allows a certain subset—or band—of frequencies. Each of these parameters will be available to the user as a clickable or draggable knob or slider. We are also hoping to incorporate a representation of the spectrogram in the GUI effects pedal for visual effect.

There are several possibilities for GUI frameworks to implement the user interface, but after some initial research [Slint](https://slint.dev/) looks promising. It is a Rust-based declarative GUI that is available as a crate and supports the needs of this project, such as knobs or sliders. We will need to learn how to use it, but fortunately there is robust documentation on the website.

Group Members: Allison Bubar, Adriana Koch, Elijah Morton, Riah Burrows, and Rafael Green-Arnone
