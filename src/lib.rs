use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use zed_extension_api::{
    self as zed, CodeLabel, CodeLabelSpan, DownloadedFileType, Extension, GithubReleaseOptions,
    LanguageServerId, LanguageServerInstallationStatus, Os, Worktree, current_platform,
    download_file, latest_github_release,
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
    register_extension,
    serde_json::{self, Map, Value, json},
    set_language_server_installation_status,
    settings::LspSettings,
};

const SERVER_ID: &str = "grails-language-server";
const GITHUB_REPO: &str = "vdassios/grails-language-server";
const JAR_ASSET_NAME: &str = "grails-language-server-all.jar";
const VERSION_DIR_PREFIX: &str = "grails-language-server-";
const UPDATE_CHECK_MARKER: &str = ".update_checked";
const UPDATE_CHECK_TTL_SECONDS: u64 = 24 * 60 * 60;

struct GrailsExtension {
    cached_jar_rel_path: Option<String>,
}

impl GrailsExtension {
    fn ensure_jar_relative_path(
        &mut self,
        language_server_id: &LanguageServerId,
    ) -> zed::Result<String> {
        if let Some(rel_path) = &self.cached_jar_rel_path
            && fs::metadata(rel_path).is_ok_and(|stat| stat.is_file())
        {
            return Ok(rel_path.clone());
        }

        let work_dir = Path::new(".");
        if let Some(now) = current_unix_seconds()
            && let Some(fresh_rel_path) = fresh_cached_jar(work_dir, now)
        {
            self.cached_jar_rel_path = Some(fresh_rel_path.clone());
            return Ok(fresh_rel_path);
        }

        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = latest_github_release(
            GITHUB_REPO,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: true,
            },
        );

        let release = match release {
            Ok(release) => release,
            Err(fetch_err) => {
                if let Some(existing) = find_existing_local_jar(work_dir) {
                    set_language_server_installation_status(
                        language_server_id,
                        &LanguageServerInstallationStatus::None,
                    );
                    self.cached_jar_rel_path = Some(existing.clone());
                    return Ok(existing);
                }
                set_language_server_installation_status(
                    language_server_id,
                    &LanguageServerInstallationStatus::Failed(fetch_err.clone()),
                );
                return Err(format!(
                    "Failed to fetch latest {GITHUB_REPO} release: {fetch_err}"
                ));
            }
        };

        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == JAR_ASSET_NAME)
            .ok_or_else(|| {
                format!(
                    "Release {} of {} does not contain expected asset {:?}",
                    release.version, GITHUB_REPO, JAR_ASSET_NAME
                )
            })?;

        let version_dir = format!("{VERSION_DIR_PREFIX}{}", release.version);
        let rel_jar_path = format!("{version_dir}/{JAR_ASSET_NAME}");

        if !fs::metadata(&rel_jar_path).is_ok_and(|stat| stat.is_file()) {
            set_language_server_installation_status(
                language_server_id,
                &LanguageServerInstallationStatus::Downloading,
            );

            fs::create_dir_all(&version_dir)
                .map_err(|err| format!("Failed to create directory {version_dir:?}: {err}"))?;

            if let Err(err) = download_file(
                &asset.download_url,
                &rel_jar_path,
                DownloadedFileType::Uncompressed,
            ) {
                let _ = fs::remove_dir_all(&version_dir);
                set_language_server_installation_status(
                    language_server_id,
                    &LanguageServerInstallationStatus::Failed(err.clone()),
                );
                return Err(format!(
                    "Failed to download {JAR_ASSET_NAME} from {}: {err}",
                    asset.download_url
                ));
            }

            prune_old_versions(work_dir, &version_dir);
        }

        if let Some(now) = current_unix_seconds() {
            let _ = write_update_check(work_dir, &release.version, now);
        }

        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::None,
        );
        self.cached_jar_rel_path = Some(rel_jar_path.clone());
        Ok(rel_jar_path)
    }

    fn resolve_jar_path(
        &mut self,
        language_server_id: &LanguageServerId,
        settings: Option<&Value>,
        shell_env: &[(String, String)],
        platform: Os,
    ) -> zed::Result<String> {
        if let Some(custom_jar) = extract_jar_path(settings) {
            return Ok(expand_tilde(custom_jar, shell_env, platform));
        }

        let rel_jar_path = self.ensure_jar_relative_path(language_server_id)?;
        let current_dir = env::current_dir()
            .map_err(|err| format!("Failed to determine extension working directory: {err}"))?;
        let abs_jar_path = current_dir.join(rel_jar_path);

        Ok(normalize_host_path(&abs_jar_path, platform))
    }
}

impl Extension for GrailsExtension {
    fn new() -> Self {
        Self {
            cached_jar_rel_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<zed::Command> {
        if language_server_id.as_ref() != SERVER_ID {
            return Err(format!("Unknown language server: {language_server_id}"));
        }

        let (platform, _arch) = current_platform();
        let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok();
        let settings = lsp_settings.as_ref().and_then(|s| s.settings.as_ref());
        let binary_settings = lsp_settings.as_ref().and_then(|s| s.binary.as_ref());

        let mut env_vars = worktree.shell_env();
        let configured_java_home = extract_java_home(settings)
            .map(|home| expand_tilde(home, &env_vars, platform));

        if let Some(java_home) = &configured_java_home {
            upsert_env(&mut env_vars, "JAVA_HOME", java_home);
        }
        if let Some(extra_env) = binary_settings.and_then(|b| b.env.as_ref()) {
            for (key, value) in extra_env {
                upsert_env(&mut env_vars, key, value);
            }
        }

        let command = if let Some(path) = binary_settings.and_then(|b| b.path.as_deref()) {
            expand_tilde(path, &env_vars, platform)
        } else if let Some(java_home) = &configured_java_home {
            java_executable_from_home(java_home, platform)
        } else if let Some(java_on_path) = worktree.which("java") {
            java_on_path
        } else if let Some(env_java_home) = find_env(&env_vars, "JAVA_HOME")
            .filter(|v| !v.is_empty())
            .map(ToOwned::to_owned)
        {
            java_executable_from_home(&env_java_home, platform)
        } else {
            return Err(
                "Could not find `java` on PATH or in JAVA_HOME. Install a JDK (11+ for Grails 4-6, 17+ for Grails 7-8) or set `lsp.grails-language-server.settings.java.home`."
                    .to_string(),
            );
        };

        let args = if let Some(custom_args) = binary_settings.and_then(|b| b.arguments.clone()) {
            custom_args
        } else {
            let jar_path =
                self.resolve_jar_path(language_server_id, settings, &env_vars, platform)?;
            build_java_args(settings, &jar_path)
        };

        Ok(zed::Command {
            command,
            args,
            env: env_vars,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<Value>> {
        if language_server_id.as_ref() != SERVER_ID {
            return Ok(None);
        }

        let user_init_options = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.initialization_options);

        Ok(Some(merge_initialization_options(user_init_options)))
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<Value>> {
        if language_server_id.as_ref() != SERVER_ID {
            return Ok(None);
        }

        let settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.settings);

        Ok(settings)
    }

    fn label_for_completion(
        &self,
        _language_server_id: &LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        let label = &completion.label;
        match completion.kind? {
            CompletionKind::Class | CompletionKind::Enum | CompletionKind::Interface => {
                let code = format!("{label} x");
                let mut spans = vec![CodeLabelSpan::code_range(0..label.len())];
                if let Some(detail) = completion.detail.filter(|d| !d.is_empty()) {
                    spans.push(CodeLabelSpan::literal(format!(" ({detail})"), None));
                }
                Some(CodeLabel {
                    code,
                    spans,
                    filter_range: (0..label.len()).into(),
                })
            }
            CompletionKind::Method | CompletionKind::Function => {
                let code = if label.contains('(') {
                    label.clone()
                } else {
                    format!("{label}()")
                };
                let mut spans = vec![CodeLabelSpan::code_range(0..code.len())];
                if let Some(detail) = completion.detail.filter(|d| !d.is_empty()) {
                    spans.push(CodeLabelSpan::literal(format!(" {detail}"), None));
                }
                Some(CodeLabel {
                    code,
                    spans,
                    filter_range: (0..label.len()).into(),
                })
            }
            CompletionKind::Property | CompletionKind::Field | CompletionKind::Variable => {
                let prefix = "def ";
                let code = format!("{prefix}{label}");
                let mut spans = vec![CodeLabelSpan::code_range(prefix.len()..code.len())];
                if let Some(detail) = completion.detail.filter(|d| !d.is_empty()) {
                    spans.push(CodeLabelSpan::literal(format!(": {detail}"), None));
                }
                Some(CodeLabel {
                    code,
                    spans,
                    filter_range: (0..label.len()).into(),
                })
            }
            _ => None,
        }
    }

    fn label_for_symbol(
        &self,
        _language_server_id: &LanguageServerId,
        symbol: Symbol,
    ) -> Option<CodeLabel> {
        let name = &symbol.name;
        match symbol.kind {
            SymbolKind::Class | SymbolKind::Interface | SymbolKind::Enum => {
                let prefix = match symbol.kind {
                    SymbolKind::Interface => "interface ",
                    SymbolKind::Enum => "enum ",
                    _ => "class ",
                };
                let code = format!("{prefix}{name}");
                Some(CodeLabel {
                    spans: vec![CodeLabelSpan::code_range(prefix.len()..code.len())],
                    filter_range: (0..name.len()).into(),
                    code,
                })
            }
            SymbolKind::Method | SymbolKind::Function | SymbolKind::Constructor => {
                let code = format!("{name}()");
                Some(CodeLabel {
                    spans: vec![CodeLabelSpan::code_range(0..name.len())],
                    filter_range: (0..name.len()).into(),
                    code,
                })
            }
            SymbolKind::Property | SymbolKind::Field | SymbolKind::Variable => {
                let prefix = "def ";
                let code = format!("{prefix}{name}");
                Some(CodeLabel {
                    spans: vec![CodeLabelSpan::code_range(prefix.len()..code.len())],
                    filter_range: (0..name.len()).into(),
                    code,
                })
            }
            _ => None,
        }
    }
}

fn current_unix_seconds() -> Option<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

fn fresh_cached_jar(root: &Path, now_unix_seconds: u64) -> Option<String> {
    let bytes = fs::read(root.join(UPDATE_CHECK_MARKER)).ok()?;
    let record: Value = serde_json::from_slice(&bytes).ok()?;
    let version = record.get("version")?.as_str()?;
    let checked_at = record.get("checked_at_unix_seconds")?.as_u64()?;

    if version.is_empty() {
        return None;
    }

    let age = now_unix_seconds.checked_sub(checked_at)?;
    if age >= UPDATE_CHECK_TTL_SECONDS {
        return None;
    }

    let rel_jar_path = format!("{VERSION_DIR_PREFIX}{version}/{JAR_ASSET_NAME}");
    if root.join(&rel_jar_path).is_file() {
        Some(rel_jar_path)
    } else {
        None
    }
}

fn write_update_check(root: &Path, version: &str, now_unix_seconds: u64) -> std::io::Result<()> {
    let payload = json!({
        "version": version,
        "checked_at_unix_seconds": now_unix_seconds,
    });
    let bytes = serde_json::to_vec(&payload).unwrap_or_default();
    fs::write(root.join(UPDATE_CHECK_MARKER), bytes)
}

fn merge_initialization_options(user_options: Option<Value>) -> Value {
    match user_options {
        Some(Value::Object(mut obj)) => {
            obj.entry("trusted".to_string())
                .or_insert(Value::Bool(true));
            Value::Object(obj)
        }
        Some(other) => other,
        None => {
            let mut obj = Map::new();
            obj.insert("trusted".to_string(), json!(true));
            Value::Object(obj)
        }
    }
}

fn extract_java_home(settings: Option<&Value>) -> Option<&str> {
    let settings = settings?;
    settings
        .get("java")
        .and_then(|j| j.get("home"))
        .and_then(Value::as_str)
        .or_else(|| settings.get("java.home").and_then(Value::as_str))
        .or_else(|| settings.get("javaHome").and_then(Value::as_str))
        .filter(|s| !s.trim().is_empty())
}

fn extract_jar_path(settings: Option<&Value>) -> Option<&str> {
    let settings = settings?;
    settings
        .get("jarPath")
        .and_then(Value::as_str)
        .or_else(|| settings.get("jar").and_then(Value::as_str))
        .filter(|s| !s.trim().is_empty())
}

fn build_java_args(settings: Option<&Value>, jar_path: &str) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(jvm_args) = settings
        .and_then(|s| s.get("jvmArgs"))
        .and_then(Value::as_array)
    {
        for arg in jvm_args {
            if let Some(s) = arg.as_str()
                && !s.is_empty()
            {
                args.push(s.to_string());
            }
        }
    }
    args.push("-jar".to_string());
    args.push(jar_path.to_string());
    args
}

fn java_executable_from_home(java_home: &str, platform: Os) -> String {
    let trimmed = java_home.trim_end_matches(['/', '\\']);
    match platform {
        Os::Windows => format!("{trimmed}\\bin\\java.exe"),
        _ => format!("{trimmed}/bin/java"),
    }
}

fn expand_tilde(path: &str, shell_env: &[(String, String)], platform: Os) -> String {
    if platform == Os::Windows {
        return path.to_string();
    }
    if path == "~" {
        if let Some(home) = find_env(shell_env, "HOME") {
            return home.to_string();
        }
    } else if let Some(rest) = path.strip_prefix("~/")
        && let Some(home) = find_env(shell_env, "HOME")
    {
        return format!("{}/{rest}", home.trim_end_matches('/'));
    }
    path.to_string()
}

fn normalize_host_path(path: &Path, platform: Os) -> String {
    let raw = path.to_string_lossy();
    if platform == Os::Windows {
        // WASI paths on Windows may start with a leading `/` before drive letters (e.g. `/C:/...`).
        let bytes = raw.as_bytes();
        if bytes.len() >= 3
            && bytes[0] == b'/'
            && bytes[1].is_ascii_alphabetic()
            && bytes[2] == b':'
        {
            return raw[1..].to_string();
        }
    }
    raw.into_owned()
}

fn find_env<'a>(env_vars: &'a [(String, String)], key: &str) -> Option<&'a str> {
    env_vars
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn upsert_env(env_vars: &mut Vec<(String, String)>, key: &str, value: &str) {
    if let Some((_, existing)) = env_vars.iter_mut().find(|(k, _)| k == key) {
        *existing = value.to_string();
    } else {
        env_vars.push((key.to_string(), value.to_string()));
    }
}

fn find_existing_local_jar(root: &Path) -> Option<String> {
    let entries = fs::read_dir(root).ok()?;
    let mut candidates: Vec<(String, PathBuf)> = Vec::new();

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(VERSION_DIR_PREFIX) {
            continue;
        }
        let jar_path = entry.path().join(JAR_ASSET_NAME);
        if jar_path.is_file() {
            candidates.push((name, jar_path));
        }
    }

    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    candidates
        .pop()
        .map(|(dir_name, _)| format!("{dir_name}/{JAR_ASSET_NAME}"))
}

fn prune_old_versions(root: &Path, keep_dir: &str) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with(VERSION_DIR_PREFIX) && name_str != keep_dir {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

register_extension!(GrailsExtension);

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_test_dir(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!(
            "zed-grails-test-{name}-{}",
            current_unix_seconds().unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn fresh_cached_jar_returns_path_within_ttl() {
        let dir = temp_test_dir("fresh");
        let jar_dir = dir.join("grails-language-server-v0.1.3-m6");
        fs::create_dir_all(&jar_dir).unwrap();
        fs::write(jar_dir.join(JAR_ASSET_NAME), b"jar").unwrap();
        write_update_check(&dir, "v0.1.3-m6", 1_000).unwrap();

        assert_eq!(
            fresh_cached_jar(&dir, 1_000 + UPDATE_CHECK_TTL_SECONDS - 1),
            Some("grails-language-server-v0.1.3-m6/grails-language-server-all.jar".to_string())
        );
        assert_eq!(
            fresh_cached_jar(&dir, 1_000 + UPDATE_CHECK_TTL_SECONDS),
            None
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fresh_cached_jar_returns_none_when_jar_missing() {
        let dir = temp_test_dir("missing-jar");
        write_update_check(&dir, "v0.1.3-m6", 1_000).unwrap();

        assert_eq!(fresh_cached_jar(&dir, 1_010), None);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn initialization_options_defaults_to_trusted() {
        assert_eq!(merge_initialization_options(None), json!({ "trusted": true }));
    }

    #[test]
    fn initialization_options_preserves_explicit_false_and_extra_keys() {
        let opts = merge_initialization_options(Some(json!({
            "trusted": false,
            "gradle": { "timeoutSeconds": 600 }
        })));
        assert_eq!(
            opts,
            json!({
                "trusted": false,
                "gradle": { "timeoutSeconds": 600 }
            })
        );
    }

    #[test]
    fn initialization_options_adds_trusted_when_missing() {
        let opts = merge_initialization_options(Some(json!({
            "cacheDir": "/tmp/grails-cache"
        })));
        assert_eq!(
            opts,
            json!({
                "cacheDir": "/tmp/grails-cache",
                "trusted": true
            })
        );
    }

    #[test]
    fn build_java_args_includes_jvm_args_before_jar() {
        let settings = json!({
            "jvmArgs": ["-Xmx2g", "-XX:+UseG1GC"]
        });
        assert_eq!(
            build_java_args(Some(&settings), "/opt/grails-language-server-all.jar"),
            vec![
                "-Xmx2g",
                "-XX:+UseG1GC",
                "-jar",
                "/opt/grails-language-server-all.jar"
            ]
        );
    }

    #[test]
    fn extract_java_home_supports_nested_dotted_and_camel_case() {
        assert_eq!(
            extract_java_home(Some(&json!({ "java": { "home": "/jdk21" } }))),
            Some("/jdk21")
        );
        assert_eq!(
            extract_java_home(Some(&json!({ "java.home": "/jdk17" }))),
            Some("/jdk17")
        );
        assert_eq!(
            extract_java_home(Some(&json!({ "javaHome": "/jdk25" }))),
            Some("/jdk25")
        );
    }

    #[test]
    fn expand_tilde_expands_unix_home() {
        let env = vec![("HOME".to_string(), "/home/sheldon".to_string())];
        assert_eq!(
            expand_tilde("~/.sdkman/candidates/java/21-tem", &env, Os::Linux),
            "/home/sheldon/.sdkman/candidates/java/21-tem"
        );
        assert_eq!(expand_tilde("/opt/java", &env, Os::Linux), "/opt/java");
    }

    #[test]
    fn normalize_host_path_strips_wasi_windows_leading_slash() {
        assert_eq!(
            normalize_host_path(Path::new("/C:/Users/dev/server.jar"), Os::Windows),
            "C:/Users/dev/server.jar"
        );
        assert_eq!(
            normalize_host_path(Path::new("/home/dev/server.jar"), Os::Linux),
            "/home/dev/server.jar"
        );
    }
}
