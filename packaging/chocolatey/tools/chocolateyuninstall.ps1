$ErrorActionPreference = 'Stop'
[array]$key = Get-UninstallRegistryKey -SoftwareName 'FluidBudgeting*'
if ($key.Count -eq 1) {
  Uninstall-ChocolateyPackage -PackageName 'fluidbudgeting' -FileType 'exe' -SilentArgs '/S' -File ($key[0].UninstallString -replace '"', '')
}
