//! Captures and audits a set of views and reports the result.

use std::path::{Path, PathBuf};

use gpui_kit::{App, Entity, Render, Window};
use serde_json::{Value, json};

use crate::{Finding, Scene, Severity, Shot, Stage, audit, golden, supported};

/// A visual test run. Captures go to `target/prism-visual/<name>/`.
pub struct Suite {
    name: String,
    out: PathBuf,
    goldens: Option<PathBuf>,
    allowed: Vec<(audit::Rule, String)>,
    captures: Vec<Value>,
    failures: usize,
}

impl Suite {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let out = target_dir().join("prism-visual").join(&name);
        // A stale capture must never pass for this run's evidence.
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).expect("the target directory is writable");
        Self {
            name,
            out,
            goldens: None,
            allowed: vec![],
            captures: vec![],
            failures: 0,
        }
    }

    /// Also compares every capture with the images in `dir`.
    pub fn goldens(mut self, dir: impl Into<PathBuf>) -> Self {
        self.goldens = Some(dir.into());
        self
    }

    /// Accepts a known finding whose subject contains `subject`. Say why at
    /// the call site; an allowance is a decision, not a way to pass.
    pub fn allow(mut self, rule: audit::Rule, subject: impl Into<String>) -> Self {
        self.allowed.push((rule, subject.into()));
        self
    }

    /// Where this suite writes its captures.
    pub fn out_dir(&self) -> &Path {
        &self.out
    }

    /// Renders, audits and records one view.
    pub fn check<V: Render + 'static>(
        &mut self,
        view: &str,
        scene: Scene,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) {
        if !supported() {
            return;
        }
        match Stage::open(scene, build) {
            Ok(mut stage) => self.check_stage(view, &mut stage),
            Err(error) => self.fail(view, &format!("could not render: {error:#}")),
        }
    }

    /// [`Suite::check`] for a stage the test already interacted with.
    pub fn check_stage(&mut self, view: &str, stage: &mut Stage) {
        let name = format!("{view}-{}", stage.scene().name());
        match stage.shot() {
            Ok(shot) => self.record(&name, &shot),
            Err(error) => self.fail(&name, &format!("could not capture: {error:#}")),
        }
    }

    fn record(&mut self, name: &str, shot: &Shot) {
        let file = format!("{name}.png");
        if let Err(error) = shot.image.save(self.out.join(&file)) {
            self.fail(name, &format!("could not write the capture: {error}"));
        }
        if let Some(dir) = &self.goldens
            && let Err(error) = golden::check(&shot.image, &dir.join(&file), &self.out)
        {
            self.fail(name, &format!("{error:#}"));
        }
        let findings: Vec<Finding> = audit::audit(shot)
            .into_iter()
            .filter(|f| {
                !self
                    .allowed
                    .iter()
                    .any(|(rule, subject)| f.rule == *rule && f.subject.contains(subject))
            })
            .collect();
        for finding in findings.iter().filter(|f| f.severity() == Severity::Defect) {
            self.fail(name, &finding.to_string());
        }
        self.captures.push(json!({
            "capture": file,
            "texts": shot.texts.len(),
            "controls": shot.elements.len(),
            "findings": findings.iter().map(|f| json!({
                "rule": f.rule.name(),
                "defect": f.severity() == Severity::Defect,
                "subject": f.subject,
                "detail": f.detail,
                "bounds": f.bounds,
            })).collect::<Vec<_>>(),
        }));
    }

    fn fail(&mut self, name: &str, why: &str) {
        self.failures += 1;
        println!("{}: {name}: {why}", self.name);
    }

    /// Writes `report.json` and ends the process with 1 if anything failed.
    pub fn finish(self) {
        if !supported() {
            println!("{}: skipped, captures need the macOS renderer", self.name);
            return;
        }
        let report = json!({
            "suite": self.name,
            "passed": self.failures == 0,
            "failures": self.failures,
            "captures": self.captures,
        });
        let path = self.out.join("report.json");
        let written = serde_json::to_string_pretty(&report)
            .map_err(anyhow::Error::from)
            .and_then(|text| Ok(std::fs::write(&path, text)?));
        if let Err(error) = written {
            println!("{}: could not write the report: {error:#}", self.name);
            std::process::exit(1);
        }
        println!(
            "{}: {} captures, {} failures; {}",
            self.name,
            self.captures.len(),
            self.failures,
            path.display()
        );
        if self.failures > 0 {
            std::process::exit(1);
        }
    }
}

/// The build's target directory: the ancestor of this test binary that Cargo
/// tags as a cache.
fn target_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.ancestors()
                .find(|dir| dir.join("CACHEDIR.TAG").exists())
                .map(Path::to_path_buf)
        })
        .unwrap_or_else(|| PathBuf::from("target"))
}
