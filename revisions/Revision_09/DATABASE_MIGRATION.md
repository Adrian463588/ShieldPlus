# Database migration

No migration was required. The feature reads existing `scan_job` metadata and `report_json` rows from schema version 1. No table, index, or column was added. List queries are bounded; a full report is fetched separately by persisted job ID.

The desktop process remains the interim SQLite writer. This does not meet the service-only writer requirement.
