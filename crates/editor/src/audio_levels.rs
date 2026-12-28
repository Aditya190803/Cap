use std::{path::Path, sync::atomic::AtomicBool};

use cap_audio::waveform_peaks_from_file;
use cap_project::{RecordingMeta, StudioRecordingMeta};
use cap_rendering::AudioLevels;

pub fn compute_audio_levels(
    recording: &RecordingMeta,
    meta: &StudioRecordingMeta,
    cancel: &AtomicBool,
) -> Result<AudioLevels, String> {
    let StudioRecordingMeta::MultipleSegments { inner } = meta else {
        return Ok(AudioLevels::default());
    };
    let mut mic = Vec::with_capacity(inner.segments.len());
    let mut system = Vec::with_capacity(inner.segments.len());
    for segment in &inner.segments {
        for (audio, out) in [
            (segment.mic.as_ref(), &mut mic),
            (segment.usable_system_audio(), &mut system),
        ] {
            out.push(match audio {
                Some(audio) => track_peaks(&recording.path(&audio.path), cancel)?,
                None => Vec::new(),
            });
        }
    }
    Ok(AudioLevels::from_waveform_peaks(&mic, &system))
}

fn track_peaks(path: &Path, cancel: &AtomicBool) -> Result<Vec<f32>, String> {
    waveform_peaks_from_file(path, cancel)
        .map_err(|error| format!("Could not read {}: {error}", path.display()))
}
