# Performance evidence

Windows 11 Pro x64 build 26300 and Ollama 0.40.19. A benign prompt sent through the native Tauri development EXE to installed gemma3:1b produced visible reply text in 8,078 ms and completed in 8,088 ms. The same scenario in the packaged-version desktop EXE reached first text in 74,149 ms and completed in 74,165 ms during concurrent ClamAV testing. These are single-run wall-clock measurements. During concurrent compilation, the earlier native attempt hit its 60 s inactivity deadline and a standalone Ollama request took 54,868 ms.

The device view measured operating-system CPU, memory and volume capacity. Its values describe the host at sample time. Whole process tree CPU/RAM, WebView2, GPU/VRAM, idle, contention with scanner workers and reliability percentile budgets remain NOT RUN.
