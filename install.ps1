# Installs Fenvyr on Windows:
#   irm https://raw.githubusercontent.com/Zubair-hussain/FENVYR/main/install.ps1 | iex
# To choose options, download this file and run it with -Small, -Create (see
# scripts/setup.ps1) or -NoModels. Nothing is installed outside your user folder.
param([switch]$Small, [switch]$Create, [switch]$NoModels)
