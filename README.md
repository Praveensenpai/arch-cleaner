<div align="center">

# arch-cleaner

**Clean Arch Linux package caches, old system logs, trash, and thumbnails from one simple checklist.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/arch-cleaner/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=archlinux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/arch-cleaner/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/arch-cleaner?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Arch%20Linux-FCC624?style=flat-square&logo=archlinux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.gif" alt="arch-cleaner showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/package.svg?color=%2389b4fa" width="16" height="16" /> | **Package Caches** | Clears downloaded Pacman and Yay cache files. |
| <img src="https://api.iconify.design/lucide/scroll-text.svg?color=%23a6e3a1" width="16" height="16" /> | **50 MB Log Cap** | Trims systemd journal logs down to 50 MB instead of wiping everything. |
| <img src="https://api.iconify.design/lucide/trash-2.svg?color=%23f9e2af" width="16" height="16" /> | **Trash & Thumbnails** | Empties user trash and clears cached thumbnail previews. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/arch-cleaner/main/install.sh | bash
```

Update anytime:

```bash
arch-cleaner update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/arch-cleaner.git
cd arch-cleaner && cargo build --release
cp target/release/arch-cleaner ~/.local/bin/
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
arch-cleaner
```

Select the items you want cleaned and press `Enter`.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
