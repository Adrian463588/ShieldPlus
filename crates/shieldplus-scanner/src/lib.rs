use std::time::Duration;

use yara_x::{Compiler, Rules, Scanner};

#[cfg(test)]
mod clamav_tests;

pub mod clamav;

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
