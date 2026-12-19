# v0.6.3 downloads, upgrades and verification

larp-more-better-v0.6.3-universal.zip is a single archive on github, as well as split across 3 volumes on the release page as .zip.001, .zip.002 and .zip.003.

This would be for anyone upgrading from v0.6.0, v0.6.1 or v0.6.2 to v0.6.3. You have to extract the files to a new folder or delete bin\shader-replace\ from your old folder so that it doesn't use the old translation files from v0.5.3.

When the game first launches it will recompile shaders and cache them in cache-v06. This is either in %LOCALAPPDATA%\larp-epoch3-frontier\cache-v06\ or install directory\cache-v06.

Get-FileHash verifies the archive against larp-more-better-v0.6.3-SHA256SUMS.txt, BUILD.txt has a pinned engine commit e605cbd and [CREDITS.md](../CREDITS.md) gives the lineage of larp-frontier as well as the commands used to build it.

| Release file | SHA-256 |
|---|---|
| `larp-more-better-v0.6.3-universal.zip` | `eee480e0a40017ea2a8523c6638ce36a11c5576791c55975e8ad9da1ddc24048` |
| `larp-more-better-v0.6.3-universal.zip.001` | `1aa6b516457a222eeda72642c0e471c248084ae6406dabecc04ab589ba5595f2` |
| `larp-more-better-v0.6.3-universal.zip.002` | `c68d5eb5cda2ca7c1793b493c4bca2939506f22758df59b30c321aafa196552a` |
| `larp-more-better-v0.6.3-universal.zip.003` | `5e748aa20d5475be36af2fdf666ed2e7bb45b94f6f7f416bc8fff34b7c1653d4` |

```powershell
Get-FileHash .\larp-more-better-v0.6.3-universal.zip -Algorithm SHA256
```
