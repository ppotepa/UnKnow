//! The audio output of the adapter, through `waveOut`.

use super::*;

pub(super) const RING: usize = 8;

pub(super) struct Slot {
    hdr: Box<WAVEHDR>,
    data: Vec<i16>,
    queued: bool,
}

/// Mono 16-bit audio output through `waveOut`.
pub struct Win32Audio {
    wave: HANDLE,
    rate: u32,
    slots: Vec<Slot>,
}

pub(super) const HDR_SIZE: u32 = std::mem::size_of::<WAVEHDR>() as u32;

impl Win32Audio {
    /// Opens the default output device at `rate` samples per second.
    pub fn open(rate: u32) -> Option<Self> {
        let fmt = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: rate, nAvgBytesPerSec: rate * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        let mut wave: HANDLE = null_mut();
        let rc = unsafe { waveOutOpen(&mut wave, 0xFFFF_FFFF, &fmt, 0, 0, 0) };
        if rc != 0 || wave.is_null() {
            return None;
        }
        let slots = (0..RING).map(|_| Slot { hdr: Box::new(unsafe { std::mem::zeroed() }), data: Vec::new(), queued: false }).collect();
        Some(Win32Audio { wave, rate, slots })
    }

    /// Releases the slot's header if the device has finished playing it.
    pub(super) fn reap(wave: HANDLE, s: &mut Slot) {
        if s.queued && unsafe { std::ptr::read_volatile(&s.hdr.dwFlags) } & WHDR_DONE != 0 {
            unsafe { waveOutUnprepareHeader(wave, &mut *s.hdr, HDR_SIZE) };
            s.queued = false;
        }
    }
}

impl AudioSink for Win32Audio {
    fn rate(&self) -> u32 {
        self.rate
    }

    fn pending(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.queued && unsafe { std::ptr::read_volatile(&s.hdr.dwFlags) } & WHDR_DONE == 0)
            .map(|s| s.data.len())
            .sum()
    }

    fn submit(&mut self, samples: &[i16]) {
        if samples.is_empty() {
            return;
        }
        let wave = self.wave;
        for s in self.slots.iter_mut() {
            Self::reap(wave, s);
        }
        let Some(s) = self.slots.iter_mut().find(|s| !s.queued) else { return };
        s.data.clear();
        s.data.extend_from_slice(samples);
        *s.hdr = unsafe { std::mem::zeroed() };
        s.hdr.lpData = s.data.as_mut_ptr() as *mut u8;
        s.hdr.dwBufferLength = (s.data.len() * 2) as u32;
        unsafe {
            if waveOutPrepareHeader(wave, &mut *s.hdr, HDR_SIZE) != 0 {
                return;
            }
            if waveOutWrite(wave, &mut *s.hdr, HDR_SIZE) != 0 {
                waveOutUnprepareHeader(wave, &mut *s.hdr, HDR_SIZE);
                return;
            }
        }
        s.queued = true;
    }
}

impl Drop for Win32Audio {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.wave);
            for s in self.slots.iter_mut() {
                if s.queued {
                    waveOutUnprepareHeader(self.wave, &mut *s.hdr, HDR_SIZE);
                    s.queued = false;
                }
            }
            waveOutClose(self.wave);
        }
    }
}
