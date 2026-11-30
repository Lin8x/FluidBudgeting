$ErrorActionPreference = 'Stop'
$packageArgs = @{
  packageName    = 'fluidbudgeting'
  fileType       = 'exe'
  url64bit       = 'https://github.com/Lin8x/FluidBudgeting/releases/download/v@VERSION@/FluidBudgeting-windows-x64-setup.exe'
  checksum64     = '@SHA256:FluidBudgeting-windows-x64-setup.exe@'
  checksumType64 = 'sha256'
  silentArgs     = '/S'
  validExitCodes = @(0)
}
Install-ChocolateyPackage @packageArgs
