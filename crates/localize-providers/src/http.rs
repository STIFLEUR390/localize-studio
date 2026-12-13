use std::time::{Duration, Instant};

use localize_domain::{ProviderConfig, ProviderTest};

use crate::error::ProviderError;

pub trait Provider {
    fn config(&self) -> &ProviderConfig;
    fn test(&self) -> Result<ProviderTest, ProviderError>;
    fn complete(&self, system: &str, user: &str) -> Result<String, ProviderError>;
}

pub struct HttpProvider {
    config: ProviderConfig,
}

impl HttpProvider {
    pub fn new(config: ProviderConfig) -> Result<Self, ProviderError> {
        config
            .validate()
            .map_err(|error| ProviderError::Invalid(error.to_string()))?;
        Ok(Self { config })
    }

    pub fn config(&self) -> &ProviderConfig {
        &self.config
    }

    fn api_key(&self) -> Result<String, ProviderError> {
        std::env::var(&self.config.api_key_env)
            .map_err(|_| ProviderError::MissingKey(self.config.api_key_env.clone()))
    }

    fn agent(&self) -> ureq::Agent {
        ureq::AgentBuilder::new()
            .timeout(Duration::from_millis(self.config.timeout_ms))
            // Aucune redirection : la clé API ne doit jamais suivre un Location
            // contrôlé par un endpoint compromis.
            .redirects(0)
            .build()
    }

    fn url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.config.endpoint.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }
}

impl Provider for HttpProvider {
    fn config(&self) -> &ProviderConfig {
        &self.config
    }

    fn test(&self) -> Result<ProviderTest, ProviderError> {
        let key = self.api_key()?;
        let start = Instant::now();
        let response = self
            .agent()
            .get(&self.url("models"))
            .set("Authorization", &format!("Bearer {key}"))
            .call();
        let latency_ms = start.elapsed().as_millis() as u64;
        let base = ProviderTest {
            ok: false,
            latency_ms,
            provider_id: self.config.id.clone(),
            model: self.config.model.clone(),
            message: String::new(),
        };
        match response {
            Ok(response) => {
                let status = response.status();
                if !(200..300).contains(&status) {
                    return Ok(ProviderTest {
                        message: format!(
                            "HTTP {status} : {}",
                            truncate(&response.into_string().unwrap_or_default(), 200)
                        ),
                        ..base
                    });
                }
                let body: serde_json::Value =
                    response.into_json().unwrap_or(serde_json::Value::Null);
                let count = body
                    .get("data")
                    .and_then(|data| data.as_array())
                    .map(|models| models.len())
                    .unwrap_or(0);
                Ok(ProviderTest {
                    ok: true,
                    message: format!("{count} modèles disponibles"),
                    ..base
                })
            }
            Err(ureq::Error::Status(code, response)) => Ok(ProviderTest {
                message: format!(
                    "HTTP {code} : {}",
                    truncate(&response.into_string().unwrap_or_default(), 200)
                ),
                ..base
            }),
            Err(error) => Ok(ProviderTest {
                message: error.to_string(),
                ..base
            }),
        }
    }

    fn complete(&self, system: &str, user: &str) -> Result<String, ProviderError> {
        let size = system.chars().count() + user.chars().count();
        if size > self.config.max_input_chars {
            return Err(ProviderError::InputTooLarge {
                size,
                limit: self.config.max_input_chars,
            });
        }
        let key = self.api_key()?;
        let payload = serde_json::json!({
            "model": self.config.model,
            "temperature": 0.2,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ]
        });
        let response = self
            .agent()
            .post(&self.url("chat/completions"))
            .set("Authorization", &format!("Bearer {key}"))
            .set("Content-Type", "application/json")
            .send_json(payload);
        match response {
            Ok(response) => {
                let status = response.status();
                if !(200..300).contains(&status) {
                    return Err(ProviderError::Status {
                        code: status,
                        message: truncate(&response.into_string().unwrap_or_default(), 300),
                    });
                }
                let value: serde_json::Value = response
                    .into_json()
                    .map_err(|error| ProviderError::Response(error.to_string()))?;
                value
                    .get("choices")
                    .and_then(|choices| choices.get(0))
                    .and_then(|choice| choice.get("message"))
                    .and_then(|message| message.get("content"))
                    .and_then(|content| content.as_str())
                    .map(str::trim)
                    .filter(|content| !content.is_empty())
                    .map(ToString::to_string)
                    .ok_or_else(|| ProviderError::Response("content vide".into()))
            }
            Err(ureq::Error::Status(code, response)) => Err(ProviderError::Status {
                code,
                message: truncate(&response.into_string().unwrap_or_default(), 300),
            }),
            Err(error) => Err(ProviderError::Http(error.to_string())),
        }
    }
}

fn truncate(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(env: &str, max_input: usize) -> ProviderConfig {
        ProviderConfig {
            id: "local".into(),
            name: "Local".into(),
            endpoint: "http://127.0.0.1:31415/v1".into(),
            model: "auto".into(),
            api_key_env: env.into(),
            timeout_ms: 5_000,
            max_input_chars: max_input,
            max_batch_items: 5,
            enabled: true,
        }
    }

    #[test]
    fn rejects_an_insecure_remote_endpoint() {
        let mut value = config("LOCALIZE_TEST_KEY", 100);
        value.endpoint = "http://api.example.com/v1".into();
        assert!(HttpProvider::new(value).is_err());
    }

    #[test]
    fn enforces_the_input_limit_before_any_call() {
        let provider = HttpProvider::new(config("LOCALIZE_TEST_MISSING", 5)).unwrap();
        let error = provider.complete("system", "user").unwrap_err();
        assert!(matches!(error, ProviderError::InputTooLarge { .. }));
    }

    #[test]
    fn reports_a_missing_key_without_network() {
        let provider = HttpProvider::new(config("LOCALIZE_TEST_MISSING", 100)).unwrap();
        let error = provider.complete("sys", "user").unwrap_err();
        assert!(matches!(error, ProviderError::MissingKey(_)));
        let test = provider.test().unwrap_err();
        assert!(matches!(test, ProviderError::MissingKey(_)));
    }

    #[test]
    fn validates_limits_and_timeouts() {
        let mut value = config("LOCALIZE_TEST_KEY", 100);
        value.timeout_ms = 0;
        assert!(value.validate().is_err());
        value.timeout_ms = 5_000;
        value.max_batch_items = 0;
        assert!(value.validate().is_err());
        value.max_batch_items = 10;
        value.max_input_chars = 0;
        assert!(value.validate().is_err());
    }

    #[test]
    fn does_not_follow_redirects_with_credentials() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let hits = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let server_hits = hits.clone();
        let server_stop = stop.clone();
        let server = std::thread::spawn(move || {
            while !server_stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream
                            .set_read_timeout(Some(Duration::from_millis(200)))
                            .ok();
                        let mut buffer = [0u8; 2048];
                        let _ = stream.read(&mut buffer);
                        server_hits.fetch_add(1, Ordering::SeqCst);
                        let response = "HTTP/1.1 302 Found\r\nLocation: /v1/models\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                        let _ = stream.write_all(response.as_bytes());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => break,
                }
            }
        });

        let env_name = "LOCALIZE_REDIRECT_TEST_KEY";
        std::env::set_var(env_name, "secret");
        let mut value = config(env_name, 100);
        value.endpoint = format!("http://{address}/v1");
        value.timeout_ms = 2_000;
        let provider = HttpProvider::new(value).unwrap();
        let result = provider.test().unwrap();
        stop.store(true, Ordering::SeqCst);
        server.join().unwrap();
        assert!(!result.ok, "un 302 doit être une erreur, pas suivi");
        assert_eq!(
            hits.load(Ordering::SeqCst),
            1,
            "le client ne doit jamais suivre la redirection"
        );
    }

    /// Test manuel contre un provider OpenAI-compatible local :
    /// `LOCALIZE_TEST_BASE_URL=... LOCALIZE_TEST_API_KEY=... \
    ///  cargo test -p localize-providers live_provider_round_trip -- --ignored`
    #[test]
    #[ignore = "requires LOCALIZE_TEST_BASE_URL and LOCALIZE_TEST_API_KEY"]
    fn live_provider_round_trip() {
        let base = std::env::var("LOCALIZE_TEST_BASE_URL").expect("LOCALIZE_TEST_BASE_URL requis");
        let key = std::env::var("LOCALIZE_TEST_API_KEY").expect("LOCALIZE_TEST_API_KEY requis");
        let env_name = "LOCALIZE_LIVE_PROVIDER_KEY";
        std::env::set_var(env_name, key);
        let mut value = config(env_name, 8_000);
        value.endpoint = base;
        value.model = std::env::var("LOCALIZE_TEST_MODEL").unwrap_or_else(|_| "auto".to_string());
        value.timeout_ms = 60_000;
        let provider = HttpProvider::new(value).unwrap();
        let test = provider.test().unwrap();
        assert!(test.ok, "test provider échoué : {}", test.message);
        let reply = provider
            .complete("Translate to French. Return only the translation.", "Hello")
            .unwrap();
        assert!(!reply.trim().is_empty(), "réponse vide");
    }
}
