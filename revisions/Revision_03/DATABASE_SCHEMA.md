# Database schema review

Canonical logical schema and data dictionary: [`docs/DATA_SCHEMA.md`](../../docs/DATA_SCHEMA.md). This revision preserves it as the source of truth and reconciles the architecture ERD reference; it does not add tables, migrations, or a runtime database.

The proposed relationships are represented in `diagrams/erd.mmd` and should be reviewed against the canonical dictionary before Sprint 1 migrations. Any future migration must define transaction/recovery behavior, foreign-key policy, retention, redaction, upgrade/downgrade handling, and test fixtures before implementation.

**Status:** documentation reviewed; migration/SQLite proof of concept NOT RUN.

