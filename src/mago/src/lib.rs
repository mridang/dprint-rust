use anyhow::{anyhow, Result};
use bumpalo::Bump;
use dprint_core::configuration::{
    get_unknown_property_diagnostics, ConfigKeyMap, ConfigurationDiagnostic, GlobalConfiguration,
};
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use dprint_core::generate_plugin_code;
use dprint_core::plugins::{
    CheckConfigUpdatesMessage, ConfigChange, FileMatchingInfo, FormatResult, PluginInfo,
    PluginResolveConfigurationResult, SyncFormatRequest, SyncHostFormatRequest, SyncPluginHandler,
};
use mago_formatter::{settings::FormatSettings, Formatter};
use mago_php_version::PHPVersion;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::borrow::Cow;

/// The settings a user can write under `mago` in `dprint.json`.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Configuration {
    /// Maximum line width.
    pub line_width: u32,
    /// Number of columns for one level of indentation.
    pub indent_width: u32,
    /// Indent with tabs instead of spaces.
    pub indent_with_tabs: bool,
}

/// Reads each user setting into `defaults`, taking the accepted names from the type itself.
fn read_settings(
    mut config: ConfigKeyMap,
    defaults: Configuration,
    diagnostics: &mut Vec<ConfigurationDiagnostic>,
) -> Configuration {
    let Ok(Value::Object(mut settings)) = serde_json::to_value(&defaults) else {
        return defaults;
    };
    let names: Vec<String> = settings.keys().cloned().collect();
    for name in names {
        let Some(value) = config.shift_remove(&name) else {
            continue;
        };
        let previous = settings.get(&name).cloned().unwrap_or_default();
        settings.insert(
            name.clone(),
            serde_json::to_value(value).unwrap_or_default(),
        );
        if let Err(err) = serde_json::from_value::<Configuration>(Value::Object(settings.clone())) {
            diagnostics.push(ConfigurationDiagnostic {
                property_name: name.clone(),
                message: err.to_string(),
            });
            settings.insert(name, previous);
        }
    }
    diagnostics.extend(get_unknown_property_diagnostics(config));
    serde_json::from_value(Value::Object(settings)).unwrap_or(defaults)
}

#[derive(Default)]
pub struct MagoPluginHandler;

impl SyncPluginHandler<Configuration> for MagoPluginHandler {
    fn plugin_info(&mut self) -> PluginInfo {
        let version = env!("CARGO_PKG_VERSION").to_string();
        PluginInfo {
            name: env!("CARGO_PKG_NAME").to_string(),
            version: version.clone(),
            config_key: "mago".to_string(),
            help_url: "https://github.com/carthage-software/mago".to_string(),
            config_schema_url: format!(
                "https://plugins.dprint.dev/mridang/dprint-plugin-rusty/{}/mago-schema.json",
                version
            ),
            update_url: None,
        }
    }

    fn license_text(&mut self) -> String {
        std::str::from_utf8(include_bytes!("../../../LICENSE"))
            .unwrap_or("License not available")
            .to_string()
    }

    fn resolve_config(
        &mut self,
        config: ConfigKeyMap,
        global_config: &GlobalConfiguration,
    ) -> PluginResolveConfigurationResult<Configuration> {
        let mut diagnostics = Vec::new();
        let config = read_settings(
            config,
            Configuration {
                line_width: global_config.line_width.unwrap_or(120),
                indent_width: u32::from(global_config.indent_width.unwrap_or(4)),
                indent_with_tabs: global_config.use_tabs.unwrap_or(false),
            },
            &mut diagnostics,
        );

        PluginResolveConfigurationResult {
            config,
            diagnostics,
            file_matching: FileMatchingInfo {
                file_extensions: vec!["php".to_string(), "phtml".to_string()],
                file_names: vec![],
            },
        }
    }

    fn check_config_updates(
        &self,
        _message: CheckConfigUpdatesMessage,
    ) -> Result<Vec<ConfigChange>> {
        Ok(vec![])
    }

    fn format(
        &mut self,
        request: SyncFormatRequest<Configuration>,
        _format_with_host: impl FnMut(SyncHostFormatRequest) -> FormatResult,
    ) -> FormatResult {
        if request.range.is_some() {
            return Ok(None);
        }

        let text = String::from_utf8_lossy(&request.file_bytes);
        let arena = Bump::new();

        let settings = FormatSettings {
            print_width: request.config.line_width as usize,
            tab_width: request.config.indent_width as usize,
            use_tabs: request.config.indent_with_tabs,
            ..Default::default()
        };

        let formatter = Formatter::new(&arena, PHPVersion::LATEST, settings);
        let file_name = request.file_path.to_string_lossy().into_owned();
        let formatted = formatter
            .format_code(Cow::Owned(file_name), Cow::Owned(text.to_string()))
            .map_err(|err| anyhow!("mago parse error: {err}"))?;

        Ok(Some(formatted.as_bytes().to_vec()))
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
dprint_core::generate_plugin_code!(MagoPluginHandler, MagoPluginHandler);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_php_without_error() {
        let arena = Bump::new();
        let formatter = Formatter::new(
            &arena,
            PHPVersion::PHP81,
            FormatSettings {
                print_width: 80,
                ..Default::default()
            },
        );
        let formatted = formatter
            .format_code(
                Cow::Borrowed("sample.php"),
                Cow::Owned("<?php class Test{function hi(){echo\"hi\";}}".to_string()),
            )
            .expect("formatter should succeed");
        assert!(!formatted.trim().is_empty());
        assert!(formatted.contains("function hi"));
    }

    #[test]
    fn reads_settings_and_reports_unknown_ones() {
        let mut map = ConfigKeyMap::new();
        map.insert("indentWithTabs".to_string(), true.into());
        map.insert("nope".to_string(), 1.into());
        let result = MagoPluginHandler.resolve_config(map, &GlobalConfiguration::default());
        assert!(result.config.indent_with_tabs);
        assert_eq!(result.config.line_width, 120);
        assert_eq!(result.diagnostics.len(), 1);
        assert_eq!(result.diagnostics[0].property_name, "nope");
    }
}
