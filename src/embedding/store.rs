//! Explicit model weight downloads, cache locations and file verification.
//!
//! Weights are cached under `$XDG_CACHE_HOME/incognito/models` (XDG on macOS too, matching the
//! rest of this workspace) or under `$INCOGNITO_MODEL_DIR` when set. Nothing downloads implicitly:
//! call [`ModelStore::download`] or run `incognito models download <id>`.

use std::env;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use etcetera::BaseStrategy;
use sha2::{Digest, Sha256};

use super::spec::{ModelFile, ModelId};

/// Location of verified model files in the local cache.
#[derive(Clone, Debug)]
pub struct ModelFiles {
    directory: PathBuf,
}

impl ModelFiles {
    /// Use an explicit directory without checking the cache.
    ///
    /// Useful when weights were placed by an external tool; [`ModelStore::verify`] should be used
    /// to check hashes before loading untrusted files.
    #[must_use]
    pub fn from_directory(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// The directory holding this model's files.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Path to the safetensors weights.
    #[must_use]
    pub fn weights(&self) -> PathBuf {
        self.directory.join("model.safetensors")
    }

    /// Path to the Hugging Face `config.json`.
    #[must_use]
    pub fn config(&self) -> PathBuf {
        self.directory.join("config.json")
    }

    /// Path to the Hugging Face `tokenizer.json`.
    #[must_use]
    pub fn tokenizer(&self) -> PathBuf {
        self.directory.join("tokenizer.json")
    }
}

/// A cache of downloaded model weights with pinned revisions and SHA-256 verification.
#[derive(Clone, Debug)]
pub struct ModelStore {
    cache_dir: PathBuf,
}

impl ModelStore {
    /// Open the default cache directory.
    ///
    /// # Errors
    ///
    /// Returns an error when the platform home/cache directory cannot be found.
    ///
    /// Uses `$INCOGNITO_MODEL_DIR` when set, otherwise
    /// `$XDG_CACHE_HOME/incognito/models` (`~/.cache/incognito/models`). On Windows the XDG variable
    /// is honoured when absolute; otherwise `%LOCALAPPDATA%\incognito\models` is used.
    pub fn new() -> Result<Self> {
        Ok(Self {
            cache_dir: default_cache_dir()?,
        })
    }

    /// Use a specific directory as the model cache (for tests or a custom installation).
    #[must_use]
    pub fn with_cache_dir(cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            cache_dir: cache_dir.into(),
        }
    }

    /// The directory holding all cached models.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// The directory for one pinned model revision.
    #[must_use]
    pub fn model_dir(&self, model: ModelId) -> PathBuf {
        self.cache_dir
            .join(model.as_str())
            .join(model.spec().revision)
    }

    /// Return the file paths when every pinned file exists with the expected size.
    ///
    /// This is a fast presence check used before loading; call [`ModelStore::verify`] to verify
    /// SHA-256 hashes as well. An error explains how to download missing weights.
    ///
    /// # Errors
    ///
    /// Returns an error if a pinned file is missing or has an unexpected size.
    pub fn files(&self, model: ModelId) -> Result<ModelFiles> {
        let directory = self.model_dir(model);
        for file in model.spec().files {
            let path = directory.join(file.path);
            let metadata = fs::metadata(&path).ok();
            if metadata.is_none_or(|meta| !meta.is_file() || meta.len() != file.bytes) {
                bail!(
                    "model weights for {model} are missing or incomplete at {}; \
                     run `incognito models download {model}` or call ModelStore::download",
                    path.display()
                );
            }
        }
        Ok(ModelFiles { directory })
    }

    /// Verify every pinned file's SHA-256 and size.
    ///
    /// # Errors
    ///
    /// Returns an error if a file is missing, truncated or has a wrong SHA-256.
    pub fn verify(&self, model: ModelId) -> Result<ModelFiles> {
        let directory = self.model_dir(model);
        for file in model.spec().files {
            let path = directory.join(file.path);
            verify_file(&path, file)
                .with_context(|| format!("verifying {model} file {}", path.display()))?;
        }
        Ok(ModelFiles { directory })
    }

    /// Whether every pinned file exists with the expected size.
    #[must_use]
    pub fn is_downloaded(&self, model: ModelId) -> bool {
        self.files(model).is_ok()
    }

    /// Download any missing or invalid files for `model`, verifying each SHA-256.
    ///
    /// This is the explicit network operation; detection never downloads automatically. Files
    /// already present and valid are skipped. Downloads go to a temporary `.part` file and are
    /// renamed only after verification.
    ///
    /// # Errors
    ///
    /// Returns an error on network failure, size mismatch, SHA-256 mismatch or filesystem failure.
    pub fn download(&self, model: ModelId) -> Result<ModelFiles> {
        let spec = model.spec();
        let directory = self.model_dir(model);
        fs::create_dir_all(&directory)
            .with_context(|| format!("creating {}", directory.display()))?;
        for file in spec.files {
            let target = directory.join(file.path);
            if target.exists() && verify_file(&target, file).is_ok() {
                continue;
            }
            if target.exists() {
                let _ = fs::remove_file(&target);
            }
            let url = spec.file_url(file.path);
            let temp = target.with_extension("part");
            download_file(&url, &temp, file)
                .with_context(|| format!("downloading {url} for {model}"))?;
            fs::rename(&temp, &target).with_context(|| format!("renaming {}", target.display()))?;
        }
        self.verify(model)
    }
}

/// Default cache directory for model weights.
///
/// # Errors
///
/// Returns an error when the platform home/cache directory cannot be found.
pub fn default_cache_dir() -> Result<PathBuf> {
    if let Some(dir) = env::var_os("INCOGNITO_MODEL_DIR") {
        return Ok(PathBuf::from(dir));
    }
    let strategy = etcetera::choose_base_strategy().context("finding the home directory")?;
    let cache = if cfg!(windows) {
        env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| strategy.cache_dir())
    } else {
        strategy.cache_dir()
    };
    Ok(cache.join("incognito").join("models"))
}

fn identify_hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn verify_file(path: &Path, expected: &ModelFile) -> Result<()> {
    let metadata = fs::metadata(path).with_context(|| format!("reading {}", path.display()))?;
    if metadata.len() != expected.bytes {
        bail!(
            "size mismatch for {}: expected {} bytes, got {}",
            path.display(),
            expected.bytes,
            metadata.len()
        );
    }
    let mut file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .with_context(|| format!("hashing {}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = identify_hex(&hasher.finalize());
    if digest != expected.sha256 {
        bail!(
            "SHA-256 mismatch for {}: expected {}, got {digest}",
            path.display(),
            expected.sha256
        );
    }
    Ok(())
}

fn download_file(url: &str, temp: &Path, expected: &ModelFile) -> Result<()> {
    let mut response = ureq::get(url)
        .header("User-Agent", "incognito")
        .call()
        .with_context(|| format!("requesting {url}"))?;
    let mut reader = response.body_mut().as_reader();
    let mut file = File::create(temp).with_context(|| format!("creating {}", temp.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut total = 0_u64;
    loop {
        let read = reader
            .read(&mut buffer)
            .with_context(|| format!("reading {url}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .with_context(|| format!("writing {}", temp.display()))?;
        hasher.update(&buffer[..read]);
        total += read as u64;
    }
    file.flush()
        .with_context(|| format!("flushing {}", temp.display()))?;
    drop(file);
    if total != expected.bytes {
        let _ = fs::remove_file(temp);
        bail!(
            "size mismatch for {url}: expected {} bytes, got {total}",
            expected.bytes
        );
    }
    let digest = identify_hex(&hasher.finalize());
    if digest != expected.sha256 {
        let _ = fs::remove_file(temp);
        bail!(
            "SHA-256 mismatch for {url}: expected {}, got {digest}",
            expected.sha256
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_files_report_a_download_hint() {
        let dir =
            env::temp_dir().join(format!("incognito-model-store-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = ModelStore::with_cache_dir(&dir);
        let error = store.files(ModelId::GraviteeBertSmall).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("incognito models download gravitee-bert-small"),
            "{message}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn verify_file_checks_size_and_digest() {
        let dir = env::temp_dir().join(format!(
            "incognito-model-verify-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("fixture.bin");
        fs::write(&path, b"hello").unwrap();
        let good = ModelFile {
            path: "fixture.bin",
            sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
            bytes: 5,
        };
        assert!(verify_file(&path, &good).is_ok());
        let wrong = ModelFile {
            sha256: "00",
            ..good
        };
        assert!(verify_file(&path, &wrong).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn downloads_and_verifies_a_local_http_file() {
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = [0_u8; 1024];
                let _ = stream.read(&mut request);
                let body = b"hello";
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.write_all(body);
            }
        });
        let dir = env::temp_dir().join(format!("incognito-model-http-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let temp = dir.join("fixture.part");
        let expected = ModelFile {
            path: "fixture.bin",
            sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
            bytes: 5,
        };
        let url = format!("http://{address}/fixture.bin");
        download_file(&url, &temp, &expected).unwrap();
        assert_eq!(fs::read(&temp).unwrap(), b"hello");
        server.join().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }
}
