<p align="center"><img src="assets/icon.png" width="96" alt="Iconița WinRepairKit"></p>

# WinRepairKit

[English](README.md) | Română

[![Descărcări](https://img.shields.io/github/downloads/RaulCapelaru/WinRepairKit/total?style=for-the-badge&label=Desc%C4%83rc%C4%83ri&color=34d399)](../../releases/latest) [![Versiune](https://img.shields.io/github/v/release/RaulCapelaru/WinRepairKit?style=for-the-badge&label=Versiune&color=2dd4bf)](../../releases/latest) [![Stele](https://img.shields.io/github/stars/RaulCapelaru/WinRepairKit?style=for-the-badge&label=Stele&color=f59e0b)](../../stargazers) [![Licență](https://img.shields.io/github/license/RaulCapelaru/WinRepairKit?style=for-the-badge&label=Licen%C8%9B%C4%83&color=8aa097)](LICENSE) [![Ko-fi](https://img.shields.io/badge/Ko--fi-Sus%C8%9Bine-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white)](https://ko-fi.com/raulcapelaru)

Trusă de reparare gratuită și open-source pentru **Windows 10 / 11**, scrisă în Rust. Un singur `.exe` mic, fără instalare, fără telemetrie.

<p align="center"><img src="assets/screenshot.png" alt="Captură de ecran WinRepairKit" width="820"></p>

## Funcții
- **Scanare rapidă**: DISM CheckHealth și ScanHealth, nu modifică nimic
- **Reparare completă**: DISM RestoreHealth, apoi SFC /scannow
- **Reparare + curățare**: adaugă curățarea component store și o verificare de disc doar-citire
- **Resetare Windows Update**: oprește serviciile de update, redenumește `SoftwareDistribution` și `catroot2`, repornește serviciile
- **Resetare rețea**: golire DNS, resetare Winsock, resetare stivă IP
- Consolă live și bară de progres reală, punct de restaurare înainte de reparații, log-uri în `Desktop\WinRepairKit_Logs`
- Română și engleză, detectate automat (comutator în bara laterală)

## Descărcare
Ia `WinRepairKit.exe` din [ultimul release](../../releases/latest). Aplicația cere drepturi de Administrator la pornire.

Windows SmartScreen poate avertiza pentru o aplicație nesemnată: apasă **More info**, apoi **Run anyway**. Poți verifica fișierul cu `SHA256SUMS.txt` din release:

```
certutil -hashfile WinRepairKit.exe SHA256
```

## Linie de comandă
`WinRepairKit-cli.exe` are aceleași acțiuni într-un meniu în consolă și poate rula nesupravegheat:

```
WinRepairKit-cli.exe --quick | --full | --full-plus | --wu | --net   [--lang ro]
```

## Ce rulează
Doar unelte Windows existente, nu instalează nimic:

| Acțiune | Comenzi |
| --- | --- |
| Scanare rapidă | `DISM /Online /Cleanup-Image /CheckHealth`, `/ScanHealth` |
| Reparare completă | `DISM /Online /Cleanup-Image /RestoreHealth`, `sfc /scannow` |
| Reparare + curățare | cele de mai sus, `DISM /StartComponentCleanup`, `chkdsk /scan` |
| Resetare Windows Update | `net stop/start wuauserv, cryptSvc, bits, msiserver`, redenumire a două foldere cache |
| Resetare rețea | `ipconfig /flushdns`, `netsh winsock reset`, `netsh int ip reset` |

## Compilare din sursă
Necesită [Rust](https://rustup.rs). Pe Windows, Windows SDK e necesar doar pentru iconița din exe.

```
cargo build --release
```

- GUI: `target\release\winrepairkit.exe`
- CLI: `target\release\winrepairkit-cli.exe`

## Probleme frecvente
- **Eroare DISM 0x800f081f**: nu găsește fișierele sursă. Conectează-te la internet sau montează un ISO Windows și rulează
  `DISM /Online /Cleanup-Image /RestoreHealth /Source:WIM:D:\sources\install.wim:1 /LimitAccess`
- **SFC „nu a putut repara unele fișiere"**: rulează din nou Reparare completă, apoi vezi `SFC_details_*.txt` din folderul de log
- **Progresul pare blocat la 20% sau 62%**: e normal la DISM, așteaptă
- **Punct de restaurare omis**: Windows permite unul la 24 de ore, repararea continuă oricum

## Susține proiectul
WinRepairKit este gratuit. Dacă ți-a economisit timp, mă poți [susține pe Ko-fi](https://ko-fi.com/raulcapelaru).

## Licență
MIT, vezi [LICENSE](LICENSE).
