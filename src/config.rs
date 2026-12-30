use std::env;

#[cfg(test)]
use std::sync::Mutex;

#[cfg(test)]
// Mutex to serialize tests that modify environment variables
static ENV_LOCK: Mutex<()> = Mutex::new(());

pub struct Config {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub vision_api_url: Option<String>,
    pub vision_api_key: Option<String>,
    pub vision_model: String,
    /// Normalisierter Basispfad: leer für `/` oder ohne abschließenden Slash.
    pub app_base_path: String,
}

/// Normalisiert einen konfigurierten Basispfad für URLs und Axum-Routing.
pub fn normalize_base_path(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() || value == "/" {
        return String::new();
    }

    let value_with_leading_slash = if value.starts_with('/') {
        value.to_string()
    } else {
        format!("/{value}")
    };

    value_with_leading_slash
        .strip_suffix('/')
        .unwrap_or(&value_with_leading_slash)
        .to_string()
}

impl Config {
    pub fn from_env() -> Self {
        // For tests, use TEST_DATABASE_URL if set, otherwise fall back to DATABASE_URL
        let database_url = env::var("TEST_DATABASE_URL")
            .or_else(|_| env::var("DATABASE_URL"))
            .unwrap_or_else(|_| "sqlite:data/recipes.db".to_string());
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080);
        let vision_api_url = env::var("VISION_API_URL").ok();
        let vision_api_key = env::var("VISION_API_KEY").ok();
        let vision_model = env::var("VISION_MODEL").unwrap_or_else(|_| "gpt-4o".to_string());
        let app_base_path = normalize_base_path(&env::var("APP_BASE_PATH").unwrap_or_default());

        Config {
            database_url,
            host,
            port,
            vision_api_url,
            vision_api_key,
            vision_model,
            app_base_path,
        }
    }

    pub fn vision_enabled(&self) -> bool {
        self.vision_api_url.is_some() && self.vision_api_key.is_some()
    }

    /// Erzeugt eine application-eigene absolute URL inklusive Basispfad.
    pub fn app_url(&self, internal_path: &str) -> String {
        format!("{}{}", self.app_base_path, internal_path)
    }

    /// Prüft vor dem Start, dass der Basispfad ein absoluter, literaler und unkodierter ASCII-Pfad ist.
    pub fn validate(&self) -> anyhow::Result<()> {
        let path = &self.app_base_path;
        if path.is_empty() {
            return Ok(());
        }

        let has_invalid_segment = path
            .split('/')
            .skip(1)
            .any(|segment| segment.is_empty() || segment == "." || segment == "..");
        let has_route_syntax = path.contains(['{', '}', ':', '*']);
        let has_invalid_character = path
            .bytes()
            .any(|byte| !(byte.is_ascii_alphanumeric() || b"/-._~!$&'()+,;=@".contains(&byte)));
        if !path.starts_with('/')
            || path.ends_with('/')
            || path.contains(['?', '#'])
            || path.contains("//")
            || has_invalid_segment
            || has_route_syntax
            || has_invalid_character
        {
            anyhow::bail!(
                "APP_BASE_PATH muss ein absoluter literaler Pfad sein; nur unkodierte ASCII-Pfadzeichen sind erlaubt, Query, Fragment, leere Segmente und Routensyntax nicht"
            );
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_uses_defaults_when_no_env_vars() {
        let _guard = ENV_LOCK.lock().unwrap();

        // Clear environment variables for this test
        env::remove_var("TEST_DATABASE_URL");
        env::remove_var("DATABASE_URL");
        env::remove_var("HOST");
        env::remove_var("PORT");
        env::remove_var("VISION_API_URL");
        env::remove_var("VISION_API_KEY");
        env::remove_var("VISION_MODEL");
        env::remove_var("APP_BASE_PATH");

        let config = Config::from_env();

        assert_eq!(config.database_url, "sqlite:data/recipes.db");
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 8080);
        assert!(config.vision_api_url.is_none());
        assert!(config.vision_api_key.is_none());
        assert_eq!(config.vision_model, "gpt-4o");
        assert_eq!(config.app_base_path, "");
        assert!(!config.vision_enabled());
    }

    #[test]
    fn config_uses_env_vars_when_set() {
        let _guard = ENV_LOCK.lock().unwrap();

        env::remove_var("TEST_DATABASE_URL");
        env::set_var("DATABASE_URL", "/custom/path.db");
        env::set_var("HOST", "0.0.0.0");
        env::set_var("PORT", "3000");
        env::set_var("APP_BASE_PATH", "/rezepte/");

        let config = Config::from_env();

        assert_eq!(config.database_url, "/custom/path.db");
        assert_eq!(config.host, "0.0.0.0");
        assert_eq!(config.port, 3000);
        assert_eq!(config.app_base_path, "/rezepte");

        // Cleanup
        env::remove_var("DATABASE_URL");
        env::remove_var("HOST");
        env::remove_var("PORT");
        env::remove_var("APP_BASE_PATH");
    }

    #[test]
    fn vision_enabled_when_both_vars_set() {
        let _guard = ENV_LOCK.lock().unwrap();

        env::set_var("VISION_API_URL", "https://api.openai.com/v1");
        env::set_var("VISION_API_KEY", "sk-test");
        env::remove_var("VISION_MODEL");

        let config = Config::from_env();

        assert!(config.vision_enabled());
        assert_eq!(config.vision_model, "gpt-4o");

        env::remove_var("VISION_API_URL");
        env::remove_var("VISION_API_KEY");
    }

    #[test]
    fn vision_disabled_when_only_url_set() {
        let _guard = ENV_LOCK.lock().unwrap();

        env::set_var("VISION_API_URL", "https://api.openai.com/v1");
        env::remove_var("VISION_API_KEY");

        let config = Config::from_env();

        assert!(!config.vision_enabled());

        env::remove_var("VISION_API_URL");
    }

    #[test]
    fn vision_model_can_be_overridden() {
        let _guard = ENV_LOCK.lock().unwrap();

        env::set_var("VISION_MODEL", "gpt-4-turbo");

        let config = Config::from_env();

        assert_eq!(config.vision_model, "gpt-4-turbo");

        env::remove_var("VISION_MODEL");
    }

    #[test]
    fn base_path_normalization_handles_root_and_trailing_slashes() {
        assert_eq!(normalize_base_path(""), "");
        assert_eq!(normalize_base_path("/"), "");
        assert_eq!(normalize_base_path("rezepte"), "/rezepte");
        assert_eq!(normalize_base_path("/rezepte/"), "/rezepte");
        assert_eq!(normalize_base_path(" /apps/rezepte/ "), "/apps/rezepte");
    }

    #[test]
    fn app_url_prefixes_internal_paths_exactly_once() {
        let _guard = ENV_LOCK.lock().unwrap();
        let mut config = Config::from_env();
        config.app_base_path = String::new();
        assert_eq!(
            config.app_url("/recipes/42?success=1"),
            "/recipes/42?success=1"
        );

        config.app_base_path = "/rezepte".to_string();
        assert_eq!(
            config.app_url("/recipes/42?success=1"),
            "/rezepte/recipes/42?success=1"
        );
        assert_eq!(config.app_url("/"), "/rezepte/");
    }

    #[test]
    fn base_path_validation_rejects_axum_route_syntax() {
        let _guard = ENV_LOCK.lock().unwrap();
        let mut config = Config::from_env();

        for invalid_path in ["/{*rest}", "/{rest}", "/:rest", "/apps/*rest"] {
            // Given: Ein Basispfad mit Axum-Capture- oder Wildcard-Syntax
            config.app_base_path = normalize_base_path(invalid_path);

            // When: Die Konfiguration vor dem Routerbau validiert wird
            let result = config.validate();

            // Then: Der Wert wird kontrolliert abgelehnt, statt in Axum zu panicen
            assert!(
                result.is_err(),
                "{invalid_path} darf nicht akzeptiert werden"
            );
        }
    }

    #[test]
    fn base_path_validation_rejects_characters_that_require_url_encoding() {
        let _guard = ENV_LOCK.lock().unwrap();
        let mut config = Config::from_env();

        for invalid_path in [
            "/my recipes",
            "/rezepte/ü",
            "/rezepte%20archiv",
            "/rezepte[1]",
            "/rezepte\\archiv",
        ] {
            // Given: Ein Basispfad mit nicht literalen oder nicht-ASCII-Zeichen
            config.app_base_path = normalize_base_path(invalid_path);

            // When: Die Konfiguration vor dem Routerbau validiert wird
            let result = config.validate();

            // Then: Der Wert wird abgelehnt, statt später nicht routbare URLs zu erzeugen
            assert!(
                result.is_err(),
                "{invalid_path} darf nicht akzeptiert werden"
            );
        }

        for valid_path in [
            "/rezepte&archiv's",
            "/apps/rezepte",
            "/rezepte+(neu)",
            "/rezepte;archiv",
            "/rezepte$archiv",
        ] {
            config.app_base_path = normalize_base_path(valid_path);
            assert!(
                config.validate().is_ok(),
                "{valid_path} muss akzeptiert werden"
            );
        }
    }

    #[test]
    fn base_path_validation_rejects_query_fragment_and_empty_segments() {
        let _guard = ENV_LOCK.lock().unwrap();
        let mut config = Config::from_env();

        config.app_base_path = "/rezepte?admin=true".to_string();
        assert!(config.validate().is_err());

        config.app_base_path = "/rezepte#admin".to_string();
        assert!(config.validate().is_err());

        for invalid_path in ["/apps//rezepte", "/rezepte//", "///", "//"] {
            config.app_base_path = normalize_base_path(invalid_path);
            assert!(
                config.validate().is_err(),
                "{invalid_path} darf nicht akzeptiert werden"
            );
        }

        config.app_base_path = "/rezepte".to_string();
        assert!(config.validate().is_ok());
    }
}
