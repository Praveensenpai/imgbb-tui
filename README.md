<div align="center">

# imgbb-tui

**Paste an image from your clipboard, upload it to imgbb, and get the link copied back automatically.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/imgbb-tui/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Controls-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/imgbb-tui/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/imgbb-tui?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux_Wayland-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.gif" alt="imgbb-tui showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/clipboard-paste.svg?color=%2389b4fa" width="16" height="16" /> | **One-Key Upload** | Press `Ctrl+V` to upload straight from your Wayland clipboard. |
| <img src="https://api.iconify.design/lucide/file-image.svg?color=%23a6e3a1" width="16" height="16" /> | **Path or Drag-and-Drop** | Also accepts typed or dropped local image paths. |
| <img src="https://api.iconify.design/lucide/copy.svg?color=%23cba6f7" width="16" height="16" /> | **Auto-Copy Link** | Copies the finished image URL back to your clipboard immediately. |
| <img src="https://api.iconify.design/lucide/history.svg?color=%23f9e2af" width="16" height="16" /> | **Recent History** | Keeps your last 50 uploaded links locally. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

Requires `wl-clipboard` on Wayland (`sudo pacman -S wl-clipboard` or `sudo apt install wl-clipboard`).

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/imgbb-tui/main/install.sh | bash
```

Update anytime:

```bash
imgbb-tui update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/imgbb-tui.git
cd imgbb-tui && cargo build --release
install -Dm 755 target/release/imgbb-tui ~/.local/bin/imgbb-tui
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

Run `imgbb-tui`. On first launch, paste your free API key from [api.imgbb.com](https://api.imgbb.com/).

| Key | Action |
| :---: | :--- |
| `Ctrl+V` | Upload image from clipboard |
| `Enter` | Upload image from typed file path |
| `Esc` / `Ctrl+C` | Quit |

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
