# Windows installer

Build the distributable installer on a 64-bit Windows machine with Rust, Inno
Setup 6 or 7, Ollama, and the `qwen2.5:3b` model installed:

```powershell
ollama pull qwen2.5:3b
.\scripts\build-windows-installer.ps1
```

The script creates `dist\CBT-Setup-x64.exe`. It bundles the CBT executable,
static assets, Ollama's CPU runtime, and the local model; expect an installer
around 2 GB. It deliberately omits optional CUDA, ROCm, and Vulkan runtimes to
keep the installer smaller. The model runs locally and is not sent to an AI
cloud service; grading therefore uses the CPU and benefits from 8 GB or more
of system memory. Allow at least 4 GB of free disk space for the installer and
installed application.

The installer adds a Windows Firewall rule for TCP port 8080 on **private
networks only**, so participants can connect over a trusted LAN. Do not mark an
untrusted network as private. Exam data is stored in
`%LOCALAPPDATA%\CBT\data` and is preserved when the application is uninstalled.

The bundled Qwen model is covered by the Qwen Research License Agreement,
which permits use and redistribution for non-commercial purposes only. The
installer includes that agreement and upstream notices. Obtain Alibaba Cloud's
separate license before commercial use or distribution.

The first-run supervisor account is `admin` / `admin123`; change the password
immediately after installation.
