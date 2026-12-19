//! Validate the requested run before opening output files or constructing its town.

use std::{io, path::Path};

use crate::{ensure_record_modes, journal, probe, run_options::Options, save, weights};

pub(super) enum Mode {
    Probe(probe::Setup),
    Resume(String),
    Save { at: u64, path: String },
    RecordOptions(String),
    Simulate,
}

pub(super) fn prepare(mut options: Options) -> io::Result<(Options, Mode)> {
    if let Some(path) = options.weights_path.as_deref() {
        let config = options.minds.ok_or_else(|| io::Error::other("--weights needs --will net or --will compare"))?;
        if options.record_run_path.is_some() {
            return Err(io::Error::other("--weights cannot be combined with --record-run"));
        }
        options.minds = Some(weights::with_weights(config, path, options.params.seed)?);
    }

    if options.probing {
        if options.scenario != world::Scenario::Road {
            return Err(io::Error::other("--probe needs --scenario road"));
        }
        let setup = probe::Setup {
            seed: options.params.seed, days: options.days, culture: options.opts.culture,
            swap: options.swap, size: options.params.size, people: options.params.people,
        };
        return Ok((options, Mode::Probe(setup)));
    }
    if let Some(path) = options.resume.take() {
        return Ok((options, Mode::Resume(path)));
    }
    if !options.without.is_empty() && !options.opts.living {
        return Err(io::Error::other("--without needs a living run (--living on, --scenario road or --script)"));
    }
    if let Some((at, path)) = options.save_at.take() {
        return Ok((options, Mode::Save { at, path }));
    }
    ensure_record_modes(options.record_path.as_deref(), options.record_run_path.as_deref())?;
    let decision_path = options.record_path.as_deref().or(options.record_run_path.as_deref());
    journal::separate_outputs(options.log_path.as_deref(), decision_path)?;
    if let Some(path) = decision_path {
        if Path::new(path).try_exists()? {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "use a new decision output file"));
        }
    }

    // TOWN-RUN-6 retains the options that affect the replay and its day digests.
    let requires_options = options.minds.is_some() || options.opts.affect || options.opts.living || options.opts.culture || options.opts.speech
        || options.opts.features != save::Features::default() || options.scenario != world::Scenario::Town || !options.without.is_empty();
    if requires_options {
        if let Some(path) = options.record_run_path.take() {
            return Ok((options, Mode::RecordOptions(path)));
        }
    }
    Ok((options, Mode::Simulate))
}
