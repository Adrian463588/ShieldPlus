use std::{fs, path::PathBuf, time::Duration};

use yara_x::{Compiler, Rules, Scanner};

#[cfg(test)]
mod clamav_tests;

pub mod bundles;
pub mod clamav;
pub mod pipeline;
pub mod quarantine;
pub mod updater;

pub struct YaraScanner {
    rules: Rules,
}

impl YaraScanner {
    /// Compiles a YARA-X source string into an in-memory rule set.
    ///
    /// # Errors
    /// Returns a parser or compiler error when the source is invalid.
    pub fn compile_rule(source: &str) -> Result<Self, String> {
        let mut compiler = Compiler::new();
        compiler
            .add_source(source)
            .map_err(|error| error.to_string())?;
        Ok(Self {
            rules: compiler.build(),
        })
    }

    /// Compiles one or more `.yar` rule files into a single YARA-X rule set.
    ///
    /// # Errors
    /// Returns an error when any file cannot be read or fails compilation.
    pub fn compile_files(paths: &[PathBuf]) -> Result<Self, String> {
        let mut compiler = Compiler::new();
        for path in paths {
            let source = fs::read_to_string(path)
                .map_err(|err| format!("Failed reading {}: {err}", path.display()))?;
            compiler
                .add_source(source.as_str())
                .map_err(|err| format!("Failed compiling {}: {err}", path.display()))?;
        }
        Ok(Self {
            rules: compiler.build(),
        })
    }

    /// Scans an in-memory byte buffer and returns matching rule identifiers.
    ///
    /// # Errors
    /// Returns a scan error when the input cannot be processed within the limit.
    pub fn scan_bytes(&self, data: &[u8]) -> Result<Vec<String>, String> {
        let mut scanner = Scanner::new(&self.rules);
        scanner
            .set_timeout(Duration::from_secs(2))
            .max_matches_per_pattern(1);
        let results = scanner.scan(data).map_err(|error| error.to_string())?;
        Ok(results
            .matching_rules()
            .map(|rule| rule.identifier().to_owned())
            .collect())
    }
}
