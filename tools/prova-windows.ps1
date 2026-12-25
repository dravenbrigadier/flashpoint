# Prova l'installer appena compilato su un Windows vero: analisi di Defender, aggiornamento, apertura, disinstallazione.
param([string]$Ver)
$ErrorActionPreference = 'Stop'
$nuovo = "$pwd\Flashpoint-Setup-$Ver.exe"
$guai = @()
function Scrivi($t) { Write-Host $t; $t >> $env:GITHUB_STEP_SUMMARY }

# --- Defender ---
$mp = Get-ChildItem "$env:ProgramData\Microsoft\Windows Defender\Platform\*\MpCmdRun.exe", "$env:ProgramFiles\Windows Defender\MpCmdRun.exe" -ErrorAction SilentlyContinue | Sort-Object { $_.VersionInfo.FileVersionRaw } -Descending | Select-Object -First 1
try { Set-Service WinDefend -StartupType Automatic; Start-Service WinDefend } catch { Write-Host "Servizio: $_" }
try { Set-MpPreference -MAPSReporting Advanced -SubmitSamplesConsent NeverSend } catch { Write-Host "Preferenze: $_" }
& $mp.FullName -SignatureUpdate | Out-Host
# Con -DisableRemediation l'analisi ignora le esclusioni e non cancella nulla. 0 = pulito, 2 = rilevato.
function Analizza($f) {
  $o = & $mp.FullName -Scan -ScanType 3 -File $f -DisableRemediation | Out-String
  $c = $LASTEXITCODE; Write-Host $o
  $n = [regex]::Matches($o, 'Threat\s*:\s*(\S+)') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Unique
  if ($c -eq 0 -and $o -match 'found no threats') { 'pulito' } elseif ($n) { "rilevato: $($n -join ', ')" } else { "analisi non riuscita (codice $c)" }
}
$dir = New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\prova"
# La stringa di prova standard degli antivirus: se non la riconosce, un "pulito" non vale nulla
$eicar = "$dir\eicar.txt"
[IO.File]::WriteAllText($eicar, 'X5O!P%@AP[4\PZX54(P^)7CC)7}$' + 'EICAR-STANDARD-' + 'ANTIVIRUS-TEST-FILE!$H+H*')
gh release download --repo $env:GITHUB_REPOSITORY --pattern 'Flashpoint-Setup-*.exe' --dir $dir --clobber
$vecchio = Get-ChildItem "$dir\Flashpoint-Setup-*.exe" | Select-Object -First 1
$s = try { Get-MpComputerStatus } catch { $null }
Scrivi "### Microsoft Defender`n`nMotore $($s.AMEngineVersion), definizioni $($s.AntivirusSignatureVersion)`n`n| File | Esito |`n| --- | --- |"
$controllo = Analizza $eicar
Scrivi "| File di prova EICAR (deve essere rilevato) | $controllo |"
if ($vecchio) { Scrivi "| $($vecchio.Name), pubblicato | $(Analizza $vecchio.FullName) |" }
foreach ($f in $nuovo, "$pwd\target\release\Flashpoint.exe") {
  $e = Analizza $f
  Scrivi "| $(Split-Path $f -Leaf), nuovo | $e |"
  if ($e -like 'rilevato*') { $guai += "Defender segnala $(Split-Path $f -Leaf)" }
}
if ($controllo -notlike 'rilevato*') { $guai += 'Defender qui non funziona: gli esiti non valgono' }

# --- installazione ---
Scrivi "`n### Installazione`n"
function Esito($nome, $ok) { Scrivi "- $(if ($ok) { 'OK' } else { 'NON RIUSCITO' }): $nome"; if (!$ok) { $script:guai += $nome } }
$casa = "$env:LOCALAPPDATA\Programs\Flashpoint"
if ($vecchio) { Start-Process $vecchio.FullName '/S' -Wait }
$p = Start-Process $nuovo '/S' -Wait -PassThru
Esito "installazione sopra la versione pubblicata" ($p.ExitCode -eq 0 -and (Get-Item "$casa\Flashpoint.exe").VersionInfo.ProductVersion -eq $Ver)
Esito "la DLL non serve più" (!(Test-Path "$casa\WebView2Loader.dll"))
$app = Start-Process "$casa\Flashpoint.exe" -PassThru
$r = $null
foreach ($i in 1..30) { Start-Sleep 2; try { $r = Invoke-WebRequest 'http://127.0.0.1:8717/api/argomenti_e_fonti' -TimeoutSec 5; break } catch {} }
$app.Refresh()
Esito "la finestra si apre" (!$app.HasExited -and $app.MainWindowTitle -like 'Flashpoint*')
Esito "risponde agli agenti" ($r.StatusCode -eq 200)
Start-Sleep 45
$n = try { (Invoke-RestMethod 'http://127.0.0.1:8717/api/ultime_notizie?quante=30').notizie.Count } catch { 0 }
Esito "raccoglie notizie vere (lette: $n)" ($n -gt 0)
if (!$app.HasExited) { $null = $app.CloseMainWindow(); $null = $app.WaitForExit(15000) }
Esito "si chiude" $app.HasExited
if (!$app.HasExited) { $app.Kill() }
Start-Process "$casa\Disinstalla.exe" '/S' -Wait; Start-Sleep 5
Esito "si disinstalla" (!(Test-Path "$casa\Flashpoint.exe"))
if ($guai) { throw ($guai -join '; ') }
