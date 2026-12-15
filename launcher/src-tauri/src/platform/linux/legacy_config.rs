use super::{Environment, Install, Runner, initial};
use crate::config::Config;
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn parse_legacy_settings(bytes: &[u8], mut config: Config) -> Result<Config> {
    let json: serde_json::Value = serde_json::from_slice(bytes)?;
    let obj = json.as_object().context("Expected a settings object")?;
    let read = |key: &str| -> Result<Option<&str>> {
        obj.get(key)
            .map(|v| {
                v.as_str()
                    .filter(|s| !s.contains(['\0', '\n', '\r']))
                    .with_context(|| format!("Invalid setting for {key}"))
            })
            .transpose()
    };
    let choice = |key: &str, allowed: &[&str]| -> Result<Option<String>> {
        let Some(s) = read(key)? else { return Ok(None) };
        ensure!(allowed.contains(&s), "Invalid setting for {key}");
        Ok(Some(s.to_lowercase()))
    };
    if let Some(r) = choice("runner", &["Proton", "Wine"])? {
        config.linux.runner = if r == "wine" {
            Runner::Wine
        } else {
            Runner::Proton
        };
    }
    if let Some(c) = choice("console", &["Series S", "Series X"])? {
        config.launch.console = c.replace(' ', "-");
    }
    if let Some(m) = choice("mode", &["Full", "Balanced", "Fast"])? {
        config.launch.prepare_mode = m;
    }
    if let Some(r) = read("resolution")? {
        ensure!(
            r == "Inherit"
                || crate::settings::SETTINGS
                    .iter()
                    .any(|d| d.key == "resolution" && d.choices.iter().any(|v| v.text == r)),
            "Invalid setting for resolution"
        );
        if r != "Inherit" {
            config.launch.resolution = r.into();
        }
    }
    for (key, allowed) in [
        ("frame_rate", &["Inherit", "20", "30", "40", "60"][..]),
        ("display_mode", &["Inherit", "Borderless", "Windowed"]),
        ("upscaler", &["Inherit", "Off", "FSR", "DLSS", "XeSS"]),
        (
            "upscaler_scale",
            &[
                "Inherit",
                "Native",
                "Ultra quality",
                "Quality",
                "Balanced",
                "Performance",
                "Ultra performance",
            ],
        ),
        ("frame_generation", &["Off", "Inherit", "2x", "3x", "4x"]),
    ] {
        if let Some(v) = choice(key, allowed)? {
            let id = if key == "upscaler_scale" {
                "upscaler_mode"
            } else {
                key
            };
            if v == "inherit" {
                config.linux.pins.remove(id);
            } else {
                config.linux.pins.insert(id.into(), v);
            }
        }
    }
    let p = &mut config.paths;
    let o = &mut config.linux;
    for (key, target) in [
        ("game", &mut p.game_dir),
        ("data", &mut p.data_dir),
        ("cache", &mut p.cache_dir),
        ("wine", &mut o.wine),
        ("proton", &mut o.proton),
        ("fsr", &mut o.fsr),
        ("wine_prefix", &mut o.wine_prefix),
        ("proton_prefix", &mut o.proton_prefix),
    ] {
        if let Some(v) = read(key)? {
            *target = v.into();
        }
    }
    config.validate()?;
    Ok(config)
}

/// The Linux/AMD port's own launcher (v0.7.1 and earlier) kept its Proton
/// folder and prefix under `paths` and its Radeon switches under `launch`,
/// keys this launcher does not read. Carry them over, so an upgrade keeps
/// the same Wine prefix and crash workarounds. Only folders that are still
/// there are taken; anything else falls back to this launcher's defaults.
fn adopt_port_settings(bytes: &[u8], c: &mut Config, data_home: &Path) {
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return;
    };
    let path = |key: &str| {
        json.pointer(&format!("/paths/{key}"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty() && !s.contains(['\0', '\n', '\r']))
            .map(PathBuf::from)
    };
    let switch = |key: &str| {
        json.pointer(&format!("/launch/{key}"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    };
    let linux = &mut c.linux;
    if linux.proton.as_os_str().is_empty() {
        if let Some(proton) = path("protonPath").filter(|p| p.join("proton").is_file()) {
            linux.proton = proton;
        }
    }
    if linux.proton_prefix.as_os_str().is_empty() {
        // With none saved, the port used the larp prefix if it held one,
        // else vodka/pfx.
        let holds_prefix =
            |p: &Path| p.join("pfx/system.reg").is_file() || p.join("system.reg").is_file();
        let prefix = path("winePrefix").or_else(|| {
            [data_home.join("larp/pfx"), data_home.join("vodka/pfx")]
                .into_iter()
                .find(|p| holds_prefix(p))
        });
        if let Some(prefix) = prefix.filter(|p| p.is_dir()) {
            linux.proton_prefix = prefix;
        }
    }
    linux.radv_bvh4 |= switch("radvBvh4");
    linux.radv_transfer_queue |= switch("radvTransferQueue");
}

pub(crate) fn candidate(base: &Path) -> Result<Option<PathBuf>> {
    if let Some(saved) = Config::read_saved(base)? {
        saved
            .validate()
            .with_context(|| format!("Repair {}", base.join("launcher-config.json").display()))?;
        return Ok(None);
    }
    let dir = Environment::capture().xdg("XDG_CONFIG_HOME", ".config")?;
    for path in [
        dir.join("vodka/launcher.json"),
        dir.join("app.skuza.vodka/launcher-config.json"),
    ] {
        if path.try_exists()? {
            return Ok(Some(path));
        }
    }
    Ok(None)
}
pub(crate) fn prior(base: &Path) -> Result<Option<Config>> {
    let Some(path) = candidate(base)? else {
        return Ok(None);
    };
    let load = || -> Result<Config> {
        let bytes = fs::read(&path)?;
        let mut c = if path.ends_with("launcher.json") {
            let mut defaults = initial(base);
            // Start with blank paths so populate can distinguish inherited
            // values from explicit saved paths, even when the paths coincide.
            defaults.paths = Default::default();
            defaults.linux.game_file.clear();
            parse_legacy_settings(&bytes, defaults)?
        } else {
            let mut c: Config = serde_json::from_slice(&bytes)?;
            c.validate()?;
            let data_home = Environment::capture().xdg("XDG_DATA_HOME", ".local/share")?;
            adopt_port_settings(&bytes, &mut c, &data_home);
            c
        };
        let env = Environment::capture();
        if let Ok(i) = Install::resolve(&env, &c.paths.shader_replace) {
            if c.paths.larp_exe.exists() {
                i.validate(&c.paths.larp_exe)?;
            }
            c.paths.larp_exe = i.core;
        }
        env.populate(&mut c)?;
        Ok(c)
    };
    load()
        .map(Some)
        .with_context(|| format!("Repair {} before importing settings", path.display()))
}
pub(crate) fn accept(base: &Path, import: bool) -> Result<Config> {
    ensure!(candidate(base)?.is_some(), "No pending settings import");
    let c = if import {
        prior(base)?.context("No settings to import")?
    } else {
        initial(base)
    };
    c.save(base)?;
    Ok(c)
}
pub(crate) fn ready(base: &Path) -> Result<()> {
    ensure!(
        candidate(base)?.is_none(),
        "Review the previous Linux launcher settings first"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schema_and_exact_scale() {
        let c = parse_legacy_settings(
            br#"{"upscaler_scale":"Quality","frame_generation":"Inherit","runner":"Wine",
                "console":"Series X","mode":"Balanced","fsr":"~/custom","future":true}"#,
            Config::default(),
        )
        .unwrap();
        assert_eq!(c.linux.runner, Runner::Wine);
        assert_eq!(c.launch.console, "series-x");
        assert_eq!(c.launch.prepare_mode, "balanced");
        assert_eq!(
            c.linux.overrides().unwrap(),
            [("LARP_UPSCALER_SCALE", "0.6666666666666666".into())]
        );
        assert_eq!(c.linux.fsr, Path::new("~/custom"));
        for bad in [
            r#"{"upscaler":"fsr"}"#,
            r#"{"game":1}"#,
            r#"{"resolution":"default"}"#,
            "null",
            "[",
        ] {
            assert!(parse_legacy_settings(bad.as_bytes(), Config::default()).is_err());
        }
    }

    #[test]
    fn port_settings_keep_proton_prefix_and_radeon_switches() {
        let root = std::env::temp_dir().join(format!("vodka-port-import-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let proton = root.join("GE-Proton11-17");
        let larp = root.join("larp/pfx");
        let custom = root.join("custom");
        fs::create_dir_all(&proton).unwrap();
        fs::write(proton.join("proton"), "").unwrap();
        fs::create_dir_all(larp.join("pfx")).unwrap();
        fs::write(larp.join("pfx/system.reg"), "").unwrap();
        fs::create_dir_all(&custom).unwrap();
        let saved = |paths: serde_json::Value, launch: serde_json::Value| {
            serde_json::to_vec(&serde_json::json!({ "paths": paths, "launch": launch })).unwrap()
        };

        // Explicit paths and switches from the port's launcher are kept.
        let mut c = Config::default();
        adopt_port_settings(
            &saved(
                serde_json::json!({ "protonPath": proton, "winePrefix": custom }),
                serde_json::json!({ "radvBvh4": true, "radvTransferQueue": false }),
            ),
            &mut c,
            &root,
        );
        assert_eq!(c.linux.proton, proton);
        assert_eq!(c.linux.proton_prefix, custom);
        assert!(c.linux.radv_bvh4);
        assert!(!c.linux.radv_transfer_queue);

        // None saved: the port's default prefix, when it holds one.
        let mut c = Config::default();
        adopt_port_settings(
            &saved(serde_json::json!({ "protonPath": "" }), serde_json::json!({})),
            &mut c,
            &root,
        );
        assert_eq!(c.linux.proton_prefix, larp);
        assert!(c.linux.proton.as_os_str().is_empty());
        assert!(!c.linux.radv_bvh4);

        // Folders that are gone, and files of other launchers, change nothing.
        let gone = root.join("gone");
        let empty = root.join("empty");
        let mut c = Config::default();
        adopt_port_settings(
            &saved(
                serde_json::json!({ "protonPath": gone, "winePrefix": gone }),
                serde_json::json!({}),
            ),
            &mut c,
            &empty,
        );
        adopt_port_settings(b"{}", &mut c, &empty);
        adopt_port_settings(b"[", &mut c, &empty);
        assert_eq!(c.linux, Config::default().linux);
        let _ = fs::remove_dir_all(&root);
    }
}
