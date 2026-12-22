//! A long take on a model that tells languages apart itself, decoded piece by
//! piece, each in the language it is in. Live, the pieces are decoded while
//! the person still talks, so only the last is left when they stop; a clip
//! that is already complete can go through the same way.

use log::{info, warn};

use super::{LanguageDecision, RunOutcome, StreamFinalizeReply, TranscriptionManager};
use crate::audio_toolkit::chunking::{join_transcripts, ChunkLength, Chunker};
use crate::engine_supervisor::{CancelMark, EngineError};
use crate::managers::audio::create_detector;
use crate::settings::get_settings;

/// Where the take should run instead: the language heard, and its model.
pub(super) type Elsewhere = (Option<String>, String);

pub(super) struct ByEar<'a> {
    tm: &'a TranscriptionManager,
    mark: CancelMark,
    chunker: Chunker,
    /// Another model may be right for the take, depending on its language.
    routing: bool,
    /// Each piece that has words.
    pieces: Vec<RunOutcome>,
    /// The first piece is in a language another model does better.
    elsewhere: Option<Elsewhere>,
    failure: Option<anyhow::Error>,
}

impl<'a> ByEar<'a> {
    pub(super) fn new(tm: &'a TranscriptionManager, length: ChunkLength) -> Self {
        let backend = get_settings(&tm.app_handle).vad_backend;
        let app_handle = tm.app_handle.clone();
        Self {
            tm,
            mark: tm.engine.cancel_mark(),
            chunker: Chunker::new(
                Box::new(move || create_detector(backend, &app_handle)),
                length,
            ),
            routing: tm.needs_model_routing(),
            pieces: Vec::new(),
            elsewhere: None,
            failure: None,
        }
    }

    pub(super) fn feed(&mut self, pcm: Vec<f32>) {
        if self.failure.is_none() && self.elsewhere.is_none() {
            let chunks = self.chunker.push(pcm);
            self.decode(chunks);
        }
    }

    /// The take a live decode heard all of, unless it is better decoded
    /// again from the start.
    pub(super) fn finish_live(mut self, recorded_samples: usize) -> StreamFinalizeReply {
        // Nothing decoded yet: a short take has a quicker way.
        if self.pieces.is_empty()
            || self.elsewhere.is_some()
            || self.chunker.samples() != recorded_samples
        {
            return Ok(None);
        }
        let while_talking = self.pieces.len();
        self.rest();
        if self.tm.engine.cancelled_since(self.mark) {
            return Err(EngineError::Cancelled);
        }
        if let Some(e) = &self.failure {
            warn!("Decoding while talking failed ({e:#}); transcribing in batch");
            return Ok(None);
        }
        info!(
            "{while_talking} of {} pieces were decoded while talking",
            self.pieces.len()
        );
        Ok(self.joined())
    }

    /// A whole clip: its words, or where it should run instead.
    pub(super) fn whole(
        mut self,
        audio: Vec<f32>,
    ) -> anyhow::Result<Result<Option<RunOutcome>, Elsewhere>> {
        self.feed(audio);
        if self.elsewhere.is_none() {
            self.rest();
        }
        if let Some(e) = self.failure {
            return Err(e);
        }
        Ok(match self.elsewhere.take() {
            Some(elsewhere) => Err(elsewhere),
            None => Ok(self.joined()),
        })
    }

    fn rest(&mut self) {
        if self.failure.is_none() {
            let chunks = self.chunker.finish();
            self.decode(chunks);
        }
    }

    fn decode(&mut self, chunks: Vec<Vec<f32>>) {
        for chunk in chunks {
            if self.elsewhere.is_some() {
                return;
            }
            // A long pause can fill a piece, and models write something for it.
            if !self.tm.has_speech(&chunk) {
                continue;
            }
            let routed = self.routing.then(LanguageDecision::by_model);
            let decoded = self.tm.decode_batch(chunk, routed);
            match decoded {
                Ok(outcome) => {
                    if self.routing && self.pieces.is_empty() {
                        let (language, model) = self.tm.route_by_ear(&outcome);
                        if Some(&model) != self.tm.get_current_model().as_ref() {
                            self.elsewhere = Some((language, model));
                            return;
                        }
                    }
                    self.pieces.push(outcome);
                }
                Err(e) => {
                    self.failure = Some(e);
                    return;
                }
            }
        }
    }

    /// The pieces as one take, in the language of most of its words.
    fn joined(self) -> Option<RunOutcome> {
        let texts: Vec<&str> = self.pieces.iter().map(|p| p.text.as_str()).collect();
        let text = join_transcripts(&texts);
        let key = crate::language_routing::language_key;
        let languages: Vec<Option<String>> = self
            .pieces
            .iter()
            .map(|p| p.model_detected_language.as_deref().map(key))
            .collect();
        let mixed = self.pieces.iter().any(|p| p.mixed)
            || languages.iter().flatten().any(|l| {
                let first = languages.iter().flatten().next();
                Some(l) != first
            });
        let most = |language: &Option<String>| -> usize {
            let same = self.pieces.iter().zip(&languages);
            same.filter(|(_, l)| *l == language)
                .map(|(p, _)| p.text.chars().count())
                .sum()
        };
        let main = (0..languages.len())
            .rev()
            .max_by_key(|i| most(&languages[*i]))?;
        let main = self.pieces.into_iter().nth(main)?;
        Some(RunOutcome {
            text,
            mixed,
            ..main
        })
    }
}
