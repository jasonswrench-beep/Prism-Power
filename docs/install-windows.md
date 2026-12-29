# Installing Prism Power on Windows

Prism Power runs on Windows 10 and 11.

## With Prism Hub

Prism Hub lists every PrismOpenResearch app, installs the ones you choose and tells you when there is a new version. Prism Power doesn't look for updates itself, because it never uses the internet.

## By itself

1. Download `Prism-Power-<version>-windows-x64-setup.exe` from the [releases page](https://github.com/jasonswrench-beep/Prism-Power/releases/latest).
2. Double-click it. The setup is signed by Jason Wrench. Windows may still say **Windows protected your PC** while the download is new. Choose **More info**, check that the publisher is Jason Wrench, then choose **Run anyway**.
3. Accept the license and finish. It installs for you alone and needs no administrator password.

Prism Power is then in the Start menu, in the **PrismOpenResearch** folder, and `.prismpower` files open in it.

The app draws its window with WebView2, which is part of current Windows. If a computer lacks it, the setup downloads it from Microsoft.

To check the download, compare its SHA-256 with the `.sha256` file on the releases page:

```powershell
Get-FileHash .\Prism-Power-<version>-windows-x64-setup.exe
```

## Updating and removing

Run a newer setup over the old one. To remove the app, use **Settings > Apps > Installed apps**. Your saved plans are kept either way.
