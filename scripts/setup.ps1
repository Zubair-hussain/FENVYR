# Downloads the model runner and one model, and checks both against known hashes.
# Usage: .\scripts\setup.ps1            1.5B model, 1.1 GB (recommended)
#        .\scripts\setup.ps1 -Small     0.5B model, 0.5 GB, for slow computers
#        .\scripts\setup.ps1 -Create    also pictures, videos and general chat, 5.3 GB more
param([switch]$Small, [switch]$Create)
