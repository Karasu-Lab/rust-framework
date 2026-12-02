use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use crate::config::Config;

#[derive(serde::Deserialize)]
struct Chunk {
    file: String,
    #[serde(default)]
    css: Vec<String>,
    #[serde(default)]
    imports: Vec<String>,
    #[serde(default)]
    integrity: String,
}

pub(crate) enum Assets {
    Native(::vite::Vite),
    Embedded {
        manifest: &'static str,
        nonce: Option<String>,
    },
}

impl Assets {
    pub fn new(config: &Config, manifest: Option<&'static str>) -> Self {
        match manifest {
            Some(manifest) => Self::Embedded { manifest, nonce: None },
            None if cfg!(target_arch = "wasm32") => Self::Embedded {
                manifest: "{}",
                nonce: None,
            },
            None => Self::Native(::vite::Vite::with_public_dir(config.app.public_path("")).watch(config.app.debug)),
        }
    }

    pub fn csp_nonce(self, value: &str) -> Self {
        match self {
            Self::Native(vite) => Self::Native(vite.csp_nonce(value)),
            Self::Embedded { manifest, .. } => Self::Embedded {
                manifest,
                nonce: Some(value.into()),
            },
        }
    }

    pub fn manifest_hash(&self) -> Option<String> {
        match self {
            Self::Native(vite) => vite.manifest_hash(),
            Self::Embedded { manifest, .. } => Some(crate::embed::hash(manifest.as_bytes())),
        }
    }

    pub fn is_running_hot(&self) -> bool {
        matches!(self, Self::Native(vite) if vite.is_running_hot())
    }

    pub fn react_refresh(&self) -> String {
        match self {
            Self::Native(vite) => vite.react_refresh(),
            _ => String::new(),
        }
    }

    pub fn tags<I, S>(&self, entries: I) -> String
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let Self::Embedded { manifest, nonce } = self else {
            let Self::Native(vite) = self else { unreachable!() };
            return vite.tags(entries);
        };
        let chunks: BTreeMap<String, Chunk> =
            serde_json::from_str(manifest).expect("the embedded Vite manifest must be valid JSON");
        let mut seen = HashSet::new();
        let mut tags = String::new();
        for entry in entries {
            let entry = entry.as_ref();
            assert!(
                chunks.contains_key(entry),
                "Vite entry `{entry}` is missing; embed the build manifest with views.vite_manifest(include_str!(...))"
            );
            render(entry, true, &chunks, nonce.as_deref(), &mut seen, &mut tags);
        }
        tags
    }
}

fn attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn render(
    key: &str,
    entry: bool,
    chunks: &BTreeMap<String, Chunk>,
    nonce: Option<&str>,
    seen: &mut HashSet<String>,
    tags: &mut String,
) {
    if !seen.insert(format!("chunk:{key}")) {
        return;
    }
    let chunk = chunks
        .get(key)
        .unwrap_or_else(|| panic!("Vite import `{key}` is missing from the embedded manifest"));
    for import in &chunk.imports {
        render(import, false, chunks, nonce, seen, tags);
    }
    let extra = nonce
        .filter(|value| !value.is_empty())
        .map(|value| format!(" nonce=\"{}\"", attribute(value)))
        .unwrap_or_default();
    for css in &chunk.css {
        if seen.insert(format!("css:{css}")) {
            let _ = write!(
                tags,
                "<link rel=\"stylesheet\" href=\"/build/{}\"{extra}>",
                attribute(css)
            );
        }
    }
    let url = format!("/build/{}", attribute(&chunk.file));
    let integrity = if chunk.integrity.is_empty() {
        String::new()
    } else {
        format!(
            " integrity=\"{}\" crossorigin=\"anonymous\"",
            attribute(&chunk.integrity)
        )
    };
    if chunk.file.ends_with(".css") {
        if seen.insert(format!("css:{}", chunk.file)) {
            let _ = write!(tags, "<link rel=\"stylesheet\" href=\"{url}\"{extra}{integrity}>");
        }
    } else if entry {
        let _ = write!(
            tags,
            "<script type=\"module\" src=\"{url}\"{extra}{integrity}></script>"
        );
    } else {
        let _ = write!(tags, "<link rel=\"modulepreload\" href=\"{url}\"{extra}{integrity}>");
    }
}
