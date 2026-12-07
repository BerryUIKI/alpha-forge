// Local-model worker mode: answers `sentiment.request` for the host.
//
// The worker speaks the same framing and handshake as every other mode; only
// the run loop differs. Model loading is lazy, so a host that only ever sends
// LLM-backed work never pays the cost of mapping a model into memory.

use std::io::{stdin, stdout};
use std::path::PathBuf;

use agent_protocol::codec::{SyncFrameReader, SyncFrameWriter};
use agent_protocol::envelope::TypedEnvelope;
use agent_protocol::error::ProtocolResult;
use agent_protocol::messages::*;

use crate::local_sentiment::{check_models, InferenceError, LocalSentimentEngine};
use crate::model_manifest::ModelManifest;

/// Identity this mode reports in `worker.hello`.
///
/// Distinct from the fixture worker's id: the host logs it and a support report
/// naming the wrong worker would send the next investigation down the wrong
/// path.
const SENTIMENT_WORKER_ID: &str = "alphaforge-local-sentiment-worker";
const SENTIMENT_WORKER_VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct SentimentWorker {
    models_dir: PathBuf,
    manifest: ModelManifest,
}

impl SentimentWorker {
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            models_dir,
            manifest: ModelManifest::default(),
        }
    }

    pub fn run(&self) -> ProtocolResult<()> {
        let mut reader = SyncFrameReader::new(stdin().lock());
        let mut writer = SyncFrameWriter::new(stdout().lock());
        let mut engine = LocalSentimentEngine::new(&self.models_dir, self.manifest.clone());

        // Report what is actually usable before accepting work. A host that
        // asked for this mode but has no model should learn that immediately
        // rather than after the first item fails; stderr carries it because
        // stdout is the protocol stream.
        let installed = engine.installed_languages();
        if installed.is_empty() {
            let missing = check_models(&self.models_dir, &self.manifest);
            for entry in &missing {
                eprintln!(
                    "[alphaforge-agent-worker] no usable model for '{}': {} ({})",
                    entry.language, entry.reason, entry.model_id
                );
            }
        } else {
            eprintln!(
                "[alphaforge-agent-worker] local sentiment ready for: {}",
                installed.join(", ")
            );
            // State where each model came from, because the answer differs: a
            // published artefact can be fetched, an exported one cannot, and a
            // support log that blurs the two sends the next investigation the
            // wrong way.
            for language in &installed {
                if let Some(spec) = self.manifest.models.get(language) {
                    match spec.source.downloadable_path() {
                        Some(path) => eprintln!(
                            "[alphaforge-agent-worker]   {language}: downloadable from {} ({path})",
                            spec.repo
                        ),
                        None => eprintln!(
                            "[alphaforge-agent-worker]   {language}: locally exported from {} (no published ONNX)",
                            spec.repo
                        ),
                    }
                }
            }
        }

        let worker_run_id = uuid::Uuid::new_v4().to_string();

        // 1. worker.hello — advertise local scoring so the host can route to it.
        let hello = TypedEnvelope::from_payload(
            &worker_run_id,
            MessagePayload::WorkerHello(WorkerHello {
                worker_id: SENTIMENT_WORKER_ID.into(),
                worker_version: SENTIMENT_WORKER_VERSION.into(),
                protocol_versions: vec![1],
                supported_features: vec![
                    "provider.broker".into(),
                    "tool.broker".into(),
                    "sentiment.local".into(),
                ],
            }),
        );
        writer.write_frame(&hello.into_raw()?)?;

        // 2. host.configure
        let Some(raw_configure) = reader.read_frame()? else {
            return Ok(());
        };
        let typed_configure = raw_configure.to_typed()?;
        let configure = match typed_configure.payload {
            MessagePayload::HostConfigure(c) => c,
            _ => return Ok(()),
        };
        let run_id = typed_configure.run_id;

        // 3. worker.ready
        let ready = TypedEnvelope::from_payload(
            &run_id,
            MessagePayload::WorkerReady(WorkerReady {
                nonce_proof: configure.nonce,
                supported_features: vec!["sentiment.local".into()],
            }),
        );
        writer.write_frame(&ready.into_raw()?)?;

        // 4. host.start
        let Some(raw_start) = reader.read_frame()? else {
            return Ok(());
        };
        let _typed_start = raw_start.to_typed()?;

        // 5. Serve sentiment requests until the host closes the pipe or asks us
        //    to stop. A malformed or failing request answers with `sentiment.error`
        //    and keeps the loop alive: one bad item must not end the run.
        while let Some(raw) = reader.read_frame()? {
            let Ok(typed) = raw.to_typed() else {
                continue;
            };

            match typed.payload {
                MessagePayload::SentimentRequest(request) => {
                    let payload = match engine.score(&request.language, &request.text) {
                        Ok(scored) => MessagePayload::SentimentResponse(SentimentResponse {
                            request_id: request.request_id,
                            probs: scored.probs,
                            model_id: engine
                                .model_id(&request.language)
                                .unwrap_or("unknown")
                                .to_string(),
                        }),
                        Err(error) => sentiment_error(&request.request_id, &error),
                    };
                    writer
                        .write_frame(&TypedEnvelope::from_payload(&run_id, payload).into_raw()?)?;
                }
                MessagePayload::RunCancel(_) | MessagePayload::WorkerShutdown(_) => break,
                // Progress and heartbeats are host-directed; ignore anything else.
                _ => {}
            }
        }

        Ok(())
    }
}

fn sentiment_error(request_id: &str, error: &InferenceError) -> MessagePayload {
    MessagePayload::SentimentError(SentimentError {
        request_id: request_id.to_string(),
        code: error.code().to_string(),
        message: error.message(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_are_reported_per_request_with_a_stable_code() {
        let error = sentiment_error(
            "req-1",
            &InferenceError::ModelNotInstalled {
                language: "zh".to_string(),
            },
        );
        match error {
            MessagePayload::SentimentError(inner) => {
                assert_eq!(inner.request_id, "req-1");
                assert_eq!(inner.code, "model_not_installed");
                assert!(inner.message.contains("zh"));
            }
            other => panic!("expected SentimentError, got {other:?}"),
        }
    }
}
