# Plan: PhotoC Rust Backend & Kotlin Android App Migration

## Goal
Port the PhotoC folder monitoring and photo optimization utility into:
1. **Rust Backend (`backend-rust/`)**: High-performance background service using `notify` crate (folder watcher), `image` crate (JPEG/PNG/WebP compression and optimization), tokio worker queue, and an Axum REST/WebSocket API server with weather-aware ambient optimization scheduling (`aeather` skill integration).
2. **Android App (`android-app/`)**: Native Kotlin Jetpack Compose mobile application to monitor watched folders, configure compression profiles, view real-time processing logs, storage savings statistics, and weather-based optimization triggers.
3. **Agent Swarm**: 15 specialized subagents working in parallel to build the backend services, image processors, API endpoints, and Android Compose UI screens.

## 15-Agent Swarm Breakdown
1. Rust Backend Core & Cargo Setup (Axum, Tokio, config)
2. Rust Folder Watcher Service (`notify` crate debounce queue)
3. Rust Image Optimization Engine (JPEG, PNG, WebP compression via `image` crate)
4. Rust Metadata Preservation Service (EXIF/ICC retention)
5. Rust REST API Endpoints (settings, stats, queue status, logs)
6. Rust Weather / Ambient Condition Module (`aeather`)
7. Rust Background Worker Daemon & Error Recovery
8. Android Kotlin Gradle & Project Scaffolding
9. Android Jetpack Compose Theme & Design System
10. Android App Navigation & Shell
11. Android Dashboard & Storage Savings Overview Screen
12. Android Watched Folder Configuration Screen
13. Android Live Processing Logs & Queue Screen
14. Android Weather & Ambient Profile Control Screen
15. Android Settings & Backup Preferences Screen
