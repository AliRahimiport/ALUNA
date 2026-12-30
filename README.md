<div align="center">

# ALUNA

### A smoother PC experience, with a Vice City state of mind.

**A Windows PC port and runtime project powered by a custom Native Engine, focused on performance, broad GPU compatibility, and a carefully crafted Persian-friendly experience.**

[Features](#-features) · [GPU support](#-gpu-support) · [Getting started](#-getting-started) · [Credits](#-credits--licenses)

</div>

---

## 👨‍💻 Creator

**ALUNA is created and developed by Engineer Ali Rahimi.**

## 🌴 About ALUNA

**ALUNA** is an independent PC port and runtime project built around its custom **Native Engine**, performance tuning, modern frame-generation technologies, and a custom launcher experience.

The project aims to make the experience smoother and more accessible across a broad range of NVIDIA GeForce GTX/RTX and AMD Radeon RX graphics cards—from older and entry-level GPUs to modern high-end hardware—while bringing a distinctive visual identity and Persian-language support to the interface. Actual feature availability depends on the GPU generation, driver, game configuration, and selected rendering technologies.

ALUNA is an ongoing project. Stability and compatibility are important development priorities, and the project is tested to reduce bugs and regressions. However, no software can be guaranteed completely bug-free across every possible hardware and software configuration. Some features and hardware configurations may require further testing, and experimental options are clearly identified as such.

## ✨ Features

- **ALUNA Native Engine** — a dedicated native engine focused on rendering efficiency, smoother gameplay, and improved performance.
- **Up to 30% higher raw FPS** — performance gains of up to 30% have been observed in tested configurations; results vary by GPU, CPU, settings, and game scene.
- **4-Frame Generation improvements** — the latest update includes improvements to the 4-frame generation experience.
- **NVIDIA DLSS Multi Frame Generation** — support for up to **6X** Multi Frame Generation on compatible configurations.
- **Intel XeSS** — support for Intel's XeSS upscaling and supported frame-generation features.
- **Persian language support** — a Persian interface, with localization still being refined.
- **VRAM-conscious tuning** — optimization work focused on making better use of available graphics memory.
- **Custom ALUNA experience** — dedicated launcher presentation, visual styling, and project-specific configuration.
- **Built-in custom music mod** — add your own music and listen to your personal tracks through the in-game radio.
- **Fully Persian trainer mod** — a dedicated, fully Persian trainer mod with a rich set of features.

## 🖥️ GPU Support

ALUNA is designed to scale across a wide range of NVIDIA GeForce GTX and RTX, and AMD Radeon RX graphics cards. This includes older GPU generations as well as newer high-end models, although individual features may not be available on every card.

| Graphics memory | Support level |
| --- | --- |
| **6 GB VRAM** | Main optimization target; recommended for the current profile |
| **4 GB VRAM** | Experimental; compatibility and performance require further testing |
| **Other VRAM capacities** | May work depending on the GPU, driver, game settings, and enabled features |

The Native Engine is intended to improve performance across supported hardware, including older GTX and RX cards. Actual results depend on the exact GPU model, driver version, CPU, game configuration, and enabled features. DLSS and XeSS capabilities also depend on compatible hardware and software.

> **Important:** 4 GB VRAM support is experimental and should not be considered equivalent to the recommended 6 GB optimization target. Not every feature is supported by every GPU generation.

## 🚀 Getting Started

1. Check the latest project notes and release information before installing.
2. Make sure your system and graphics drivers are up to date.
3. Use a legitimate copy of the required game. **Game files are not included** in this repository.
4. Back up your existing configuration and save data before testing a new build.
5. Read the release notes for known issues and hardware-specific limitations.

> Installation steps and verified download links will be added here when an official ALUNA release is published.

## 🧪 Experimental Features

Some optimizations are still being evaluated, especially on systems with **4 GB of VRAM**. Performance and stability can vary significantly between GPUs and driver versions.

When reporting a problem, include:
- ALUNA version
- GPU model and VRAM capacity
- Graphics driver version
- Windows version
- The feature or setting that was enabled
- A short description of the issue and steps to reproduce it

Please do not include game files, personal information, or other copyrighted material in issue reports.

## 🗺️ Roadmap

- [x] Persian interface support (ongoing localization)
- [x] DLSS Multi Frame Generation up to 6X on compatible configurations
- [x] Intel XeSS support
- [x] ALUNA Native Engine
- [x] Up to 30% raw-FPS improvement in tested configurations
- [x] Improvements to 4-Frame Generation
- [x] Optimization profile targeting 6 GB GPUs
- [x] Experimental optimization and compatibility work for 4 GB GPUs
- [x] Compatibility work across NVIDIA GTX/RTX and AMD Radeon RX generations
- [x] Built-in custom music mod for personal in-game radio playlists
- [x] Fully Persian trainer mod
- [ ] Further refinement of Persian localization
- [ ] More compatibility testing across GPU generations
- [ ] Expanded documentation and troubleshooting guides

## 🤝 Feedback & Bug Reports

Found a bug or have a suggestion? Please use the repository's **Issues** tab.

Before opening an issue, check whether a similar report already exists. Include your system information and clear reproduction steps so the issue can be investigated.

## ⚖️ Independence & Disclaimer

ALUNA is an independent community project. It is **not affiliated with, endorsed by, or sponsored by Rockstar Games or any other game publisher or hardware vendor**.

This repository does not include the original game, game assets, saves, or other copyrighted game content. You must provide your own legitimate game copy.

All product names and trademarks belong to their respective owners. NVIDIA DLSS and Intel XeSS are technologies and trademarks of their respective owners; their mention does not imply endorsement.

## 🙏 Credits & Acknowledgements

A sincere thank-you to the developers and contributors behind **ReShade**, **SHADDER**, **LARP**, **VODKA**, and **Krosene**. Their projects, code, and technical work helped inform and support parts of ALUNA.

We are grateful to the open-source community for sharing knowledge and building tools that make projects like this possible.

ALUNA also builds on or references other upstream components identified in the project notices, including work associated with **VIctory Suspect**, **VGLALALA/vodka-rdna**, **OptiScaler**, **AMD-NR**, and **Tequila**.

Please see [`ALUNA-NOTICE.md`](ALUNA-NOTICE.md), the accompanying `LICENSE`, and any third-party license or attribution files for detailed copyright and license information. This acknowledgement does not replace the license terms or attribution requirements of any upstream project.

ALUNA's source tree currently identifies **GPL-3.0-or-later** as its project license. If you redistribute modified source or binaries, preserve the applicable license terms, copyright notices, and upstream attributions.

---

<div align="center">

**ALUNA — Built for smoother frames and a little Vice City atmosphere.**

</div>
