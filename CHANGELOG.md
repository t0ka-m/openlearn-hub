# Changelog

All notable changes to this project should be documented in this file.

The format is based on Keep a Changelog principles, adapted for this project.

## [Unreleased]

### Added

- Static frontend served by the Rust backend
- Frontend-facing API namespace under `/api`
- Health endpoint and backend route tests
- Frontend smoke coverage through backend tests
- Dockerfile and GitHub Actions workflow scaffolding
- Project documentation in `README.md`

### Changed

- Backend startup now supports configurable `DATABASE_URL` and `BIND_ADDR`
- Backend app wiring was refactored to make route composition and testing easier

### Fixed

- Removed backend lint issues
- Improved backend readiness for frontend development
