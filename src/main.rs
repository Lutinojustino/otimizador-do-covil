//! Otimizador do Covil — aplicativo nativo Windows em Rust.
//!
//! Sem navegador, sem Electron, sem dependências externas:
//! interface Win32 direta + biblioteca padrão. Janela própria, instalável,
//! executável pequeno e consumo mínimo — o oposto de um app Electron.
//!
//! Regras do produto (iguais à v1): só otimização do Windows, limpeza segura,
//! ajustes reversíveis, nada de desativar antivírus, nada de "limpar registro",
//! nada de promessa de FPS. Ação destrutiva pede confirmação antes.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime};

// ---------------------------------------------------------------------------
// Ações de otimização (lista fechada: a interface só chama estes IDs)
// ---------------------------------------------------------------------------

fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
    if !cfg!(windows) {
        return Err("Esta ação só funciona no Windows.".into());
    }
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    match cmd.output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if out.status.success() {
                Ok(text)
            } else if !err.is_empty() {
                Err(err)
            } else if !text.is_empty() {
                Err(text)
            } else {
                Err(format!("O comando terminou com código {:?}.", out.status.code()))
            }
        }
        Err(e) => Err(format!("Não consegui executar {program}: {e}")),
    }
}

fn run_ps(script: &str) -> Result<String, String> {
    let full = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $OutputEncoding=[Text.Encoding]::UTF8; {script}"
    );
    run_cmd(
        "powershell.exe",
        &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &full],
    )
}

fn spawn_tool(program: &str, args: &[&str]) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("Esta ação só funciona no Windows.".into());
    }
    if program.to_lowercase().ends_with(".msc") {
        // .msc abre pela associação do Windows (ShellExecute via
        // Start-Process): mmc.exe direto devolve erro 740 (elevação).
        return run_ps(&format!("Start-Process {}", ps_quote(program)))
            .map(|_| ())
            .map_err(|e| format!("Não consegui abrir {program}: {}", short_error(&e)));
    }
    Command::new(program)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não consegui abrir {program}: {e}"))
}

fn open_target(target: &str) -> Result<(), String> {
    spawn_tool("rundll32", &["url.dll,FileProtocolHandler", target])
}

/// Antes da primeira alteração, guarda energia/Game Mode/transparência atuais
/// em %LOCALAPPDATA%\OtimizadorDoCovil\backup-otimizador.json
fn backup_once() {
    if !cfg!(windows) {
        return;
    }
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(base).join("OtimizadorDoCovil");
    let path = dir.join("backup-otimizador.json");
    if path.exists() {
        return;
    }
    let plan = run_cmd("powercfg", &["/getactivescheme"]).unwrap_or_default();
    let game = run_cmd(
        "reg",
        &["query", r"HKCU\Software\Microsoft\GameBar", "/v", "AutoGameModeEnabled"],
    )
    .unwrap_or_default();
    let transp = run_cmd(
        "reg",
        &[
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "EnableTransparency",
        ],
    )
    .unwrap_or_default();
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "");
    let json = format!(
        "{{\n  \"plano_energia\": \"{}\",\n  \"game_mode\": \"{}\",\n  \"transparencia\": \"{}\"\n}}\n",
        esc(&plan),
        esc(&game),
        esc(&transp)
    );
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(path, json);
}

fn reg_dword(path: &str, name: &str, value: u32) -> Result<String, String> {
    backup_once();
    run_cmd(
        "reg",
        &["add", path, "/v", name, "/t", "REG_DWORD", "/d", &value.to_string(), "/f"],
    )
}

fn reg_string(path: &str, name: &str, value: &str) -> Result<String, String> {
    backup_once();
    run_cmd("reg", &["add", path, "/v", name, "/t", "REG_SZ", "/d", value, "/f"])
}

fn set_power(guid: &str) -> Result<String, String> {
    backup_once();
    run_cmd("powercfg", &["/setactive", guid])
}

fn clean_temp() -> String {
    if !cfg!(windows) {
        return "✗ Limpeza de temporários: só funciona no Windows.".into();
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(t) = std::env::var("TEMP") {
        dirs.push(PathBuf::from(t));
    }
    if let Ok(root) = std::env::var("SystemRoot") {
        dirs.push(PathBuf::from(root).join("Temp"));
    }
    let cutoff = SystemTime::now() - Duration::from_secs(24 * 3600);
    let (mut freed, mut removed, mut skipped) = (0u64, 0u64, 0u64);
    fn walk(dir: &PathBuf, cutoff: SystemTime, freed: &mut u64, removed: &mut u64, skipped: &mut u64) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                walk(&path, cutoff, freed, removed, skipped);
                continue;
            }
            let old = meta.modified().map(|m| m < cutoff).unwrap_or(false);
            if !old {
                *skipped += 1;
                continue;
            }
            let size = meta.len();
            match std::fs::remove_file(&path) {
                Ok(()) => {
                    *freed += size;
                    *removed += 1;
                }
                Err(_) => *skipped += 1, // em uso ou sem permissão: ignora, sem forçar
            }
        }
    }
    for dir in &dirs {
        walk(dir, cutoff, &mut freed, &mut removed, &mut skipped);
    }
    format!(
        "✓ Temporários limpos: {:.1} MB liberados em {} arquivo(s) com mais de 1 dia. {} recente(s)/em uso foram mantidos.",
        freed as f64 / 1024.0 / 1024.0,
        removed,
        skipped
    )
}

fn diagnostic() -> String {
    if !cfg!(windows) {
        return "Demonstração fora do Windows: abra o aplicativo no seu PC para ver o diagnóstico real.".into();
    }
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$os=Get-CimInstance Win32_OperatingSystem
$cpu=Get-CimInstance Win32_Processor | Select-Object -First 1
$disk=Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$env:SystemDrive'"
$tempBytes=(Get-ChildItem $env:TEMP -Recurse -File -Force | Measure-Object Length -Sum).Sum
if(-not $tempBytes){$tempBytes=0}
$plan=((powercfg /getactivescheme) -join ' ') -replace '.*\(([^)]*)\).*','$1'
$game=(Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar').AutoGameModeEnabled
$transp=(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize').EnableTransparency
$startup=@(Get-CimInstance Win32_StartupCommand | Group-Object { $exe=$_.Command.Trim(); if($exe.StartsWith('"')){ $exe=($exe -split '"')[1] } elseif($exe -match '^(.+?\.exe)'){ $exe=$Matches[1] }; $exe=[Environment]::ExpandEnvironmentVariables($exe).ToLowerInvariant().Replace('/','\'); "$($_.Name.ToLowerInvariant())|$exe" }).Count
$ramFree=[math]::Round($os.FreePhysicalMemory/1MB,1); $ramTotal=[math]::Round($os.TotalVisibleMemorySize/1MB,1)
$diskFree=[math]::Round($disk.FreeSpace/1GB,1); $diskTotal=[math]::Round($disk.Size/1GB,1)
$tempMB=[math]::Round($tempBytes/1MB,1)
$up=[math]::Round(((Get-Date)-$os.LastBootUpTime).TotalHours,1)
$gameTxt=if($game -eq 1){'Ligado'}elseif($game -eq 0){'Desligado'}else{'Padrão do Windows'}
$transpTxt=if($transp -eq 0){'Desligada'}else{'Ligada'}
$gpu=(Get-CimInstance Win32_VideoController | Sort-Object AdapterRAM -Descending | Select-Object -First 1).Name
$lines=@(
 "$env:COMPUTERNAME · $($os.Caption) (build $($os.BuildNumber))",
 "$($cpu.Name.Trim()) · uso $($cpu.LoadPercentage)%   |   GPU: $gpu",
 "RAM: $ramFree GB livres de $ramTotal GB   |   Disco C:: $diskFree GB livres de $diskTotal GB   |   Temporários: $tempMB MB",
 "Ligado há $up h   |   Modo de Jogo: $gameTxt   |   Transparência: $transpTxt   |   Energia: $plan   |   Inicialização: $startup programas"
)
if($diskTotal -gt 0 -and $diskFree/$diskTotal -lt 0.15){$lines+='⚠ Disco com menos de 15% livre: trava atualização e deixa tudo lento. Limpe temporários/Lixeira.'}
if($tempMB -gt 500){$lines+='⚠ Mais de 500 MB de temporários: vale limpar.'}
if($up -gt 72){$lines+='⚠ Mais de 3 dias sem reiniciar. Reiniciar de verdade resolve muita lentidão boba.'}
if($startup -gt 15){$lines+='⚠ Muita coisa na inicialização. Revise e desligue só o que você reconhece.'}
$drvRede=Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceClass -eq 'NET' -and $_.DriverDate } | Sort-Object DriverDate -Descending | Select-Object -First 1
if($drvRede -and ($drvRede.DriverProviderName -match 'Microsoft' -or ((Get-Date)-$drvRede.DriverDate).TotalDays -gt 730)){
  $lines+="⚠ Driver de rede desatualizado: $($drvRede.DeviceName), $($drvRede.DriverProviderName) $($drvRede.DriverVersion) de $($drvRede.DriverDate.ToString('dd/MM/yyyy')). Atualize em Sistema e extras > Driver de rede: buscar."
}
$drvGpu=Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceClass -eq 'DISPLAY' -and $_.DriverDate } | Sort-Object DriverDate -Descending | Select-Object -First 1
if($drvGpu -and ((Get-Date)-$drvGpu.DriverDate).TotalDays -gt 730){
  $lines+="⚠ Driver de vídeo antigo: $($drvGpu.DeviceName), de $($drvGpu.DriverDate.ToString('dd/MM/yyyy')). Atualize pelo site da AMD/NVIDIA/Intel."
}
if(Get-Command winget -ErrorAction SilentlyContinue){
  $wg=& winget upgrade --accept-source-agreements 2>$null | Out-String
  if($wg -match '(\d+)\s+(atualiza|upgrades? available)'){
    $lines+="⚠ $($Matches[1]) programa(s) com atualização disponível. Veja em Debloat e drivers > Atualizações de apps."
  }
}
$lines -join "`n"
"#;
    match run_ps(script) {
        Ok(text) if !text.is_empty() => text,
        _ => "Não consegui ler o diagnóstico agora. Clique em Atualizar em alguns segundos.".into(),
    }
}

const DEBLOAT_LIST_PS: &str = r#"
$padroes=@('Microsoft.BingNews','Microsoft.BingWeather','Microsoft.GetHelp','Microsoft.Getstarted','Microsoft.MicrosoftOfficeHub','Microsoft.MicrosoftSolitaireCollection','Microsoft.People','Microsoft.SkypeApp','Microsoft.WindowsFeedbackHub','Microsoft.WindowsMaps','Microsoft.Clipchamp','MicrosoftTeams','Microsoft.Copilot','Microsoft.Windows.DevHome','Microsoft.Todos','Microsoft.PowerAutomateDesktop','Microsoft.549981C3F5F10','Microsoft.YourPhone','Microsoft.MixedReality.Portal','MicrosoftWindows.Client.WebExperience','*CandyCrush*','*Disney*','*Solitaire*')
$achados=@()
foreach($p in $padroes){ $achados+=Get-AppxPackage -Name $p -ErrorAction SilentlyContinue }
$achados | Sort-Object Name -Unique | ForEach-Object { "• $($_.Name)" }
"#;

const DEBLOAT_REMOVE_PS: &str = r#"
$padroes=@('Microsoft.BingNews','Microsoft.BingWeather','Microsoft.GetHelp','Microsoft.Getstarted','Microsoft.MicrosoftOfficeHub','Microsoft.MicrosoftSolitaireCollection','Microsoft.People','Microsoft.SkypeApp','Microsoft.WindowsFeedbackHub','Microsoft.WindowsMaps','Microsoft.Clipchamp','MicrosoftTeams','Microsoft.Copilot','Microsoft.Windows.DevHome','Microsoft.Todos','Microsoft.PowerAutomateDesktop','Microsoft.549981C3F5F10','Microsoft.YourPhone','Microsoft.MixedReality.Portal','MicrosoftWindows.Client.WebExperience','*CandyCrush*','*Disney*','*Solitaire*')
$removidos=@(); $falhas=@()
foreach($p in $padroes){
  Get-AppxPackage -Name $p -ErrorAction SilentlyContinue | ForEach-Object {
    try{ Remove-AppxPackage -Package $_.PackageFullName -ErrorAction Stop; $removidos+=$_.Name }
    catch{ $falhas+=$_.Name }
  }
}
$lines=@()
if($removidos){ $lines+="Removidos ($($removidos.Count)): $($removidos -join ', ')" }
if($falhas){ $lines+="Não deu para remover: $($falhas -join ', ')" }
if(-not $removidos -and -not $falhas){ $lines+='Nada da lista segura estava instalado.' }
$lines+='Xbox, Game Bar, Loja, Terminal, Fotos e Calculadora foram preservados de propósito. Tudo removido pode voltar pela Microsoft Store.'
$lines -join "`n"
"#;

/// Remoção do Microsoft Edge pelo desinstalador oficial dele.
/// O WebView2 (EdgeWebView) é outro componente, usado por programas
/// como Teams/Outlook novo, e fica de propósito.
const EDGE_REMOVE_PS: &str = r#"
$ErrorActionPreference='SilentlyContinue'
$lines=@()
$edgeDir="${env:ProgramFiles(x86)}\Microsoft\Edge"
$edgeApp="$edgeDir\Application"
$edgeExe="$edgeApp\msedge.exe"
# Trava anti-retorno primeiro: mesmo se a remoção precisar de reinício,
# o atualizador já fica proibido de reinstalar o navegador (só ele,
# pelo GUID; o WebView2 continua atualizando).
$pol='HKLM:\SOFTWARE\Policies\Microsoft\EdgeUpdate'
New-Item $pol -Force | Out-Null
New-ItemProperty $pol -Name 'Install{56EB18F8-B008-4CBD-B6D2-8C97FE7E9062}' -Value 0 -PropertyType DWord -Force | Out-Null
New-ItemProperty $pol -Name 'Update{56EB18F8-B008-4CBD-B6D2-8C97FE7E9062}' -Value 0 -PropertyType DWord -Force | Out-Null
New-ItemProperty 'HKLM:\SOFTWARE\Microsoft\EdgeUpdate' -Name 'DoNotUpdateToEdgeWithChromium' -Value 1 -PropertyType DWord -Force | Out-Null
$lines+='Trava anti-retorno aplicada (política do EdgeUpdate só para o navegador; WebView2 intacto).'
# Os serviços/tarefas do EdgeUpdate são compartilhados com o WebView2.
# Eles só ficam desligados enquanto a pasta do navegador está sendo
# removida; com o Edge fora, voltam ao padrão para o WebView2 seguir
# recebendo atualização. Quem impede o navegador de voltar é a
# política acima, não o serviço desligado.
function Restaurar-AtualizadorWebView2 {
  Set-Service edgeupdate -StartupType Automatic -ErrorAction SilentlyContinue
  Set-Service edgeupdatem -StartupType Manual -ErrorAction SilentlyContinue
  Get-ScheduledTask -TaskName 'MicrosoftEdgeUpdateTaskMachine*' -ErrorAction SilentlyContinue | Enable-ScheduledTask | Out-Null
  $script:lines+='Serviços e tarefas do EdgeUpdate religados (edgeupdate Automático, edgeupdatem Manual) para o WebView2 continuar atualizando; a trava anti-retorno do navegador continua valendo.'
}
if(Test-Path $edgeExe){
  $setup=Get-ChildItem "$edgeApp\*\Installer\setup.exe" | Sort-Object FullName -Descending | Select-Object -First 1
  Stop-Process -Name msedge -Force -ErrorAction SilentlyContinue
  if($setup){
    $p=Start-Process $setup.FullName -ArgumentList '--uninstall','--system-level','--verbose-logging','--force-uninstall' -Wait -PassThru
    $lines+="Desinstalador oficial do Edge rodou (código $($p.ExitCode))."
    Start-Sleep -Seconds 3
  }
}
if(Test-Path $edgeExe){
  # Recusou mesmo forçado (caso real: código 93 e pasta resistindo).
  # Desliga os serviços/tarefas de atualização do Edge, toma posse da
  # pasta pelo SID de administradores (sem depender do idioma) e apaga.
  foreach($svc in 'edgeupdate','edgeupdatem'){
    Stop-Service $svc -Force -ErrorAction SilentlyContinue
    Set-Service $svc -StartupType Disabled -ErrorAction SilentlyContinue
  }
  Get-ScheduledTask -TaskName 'MicrosoftEdgeUpdateTaskMachine*' -ErrorAction SilentlyContinue | Disable-ScheduledTask | Out-Null
  Stop-Process -Name msedge,MicrosoftEdgeUpdate -Force -ErrorAction SilentlyContinue
  & takeown.exe /f $edgeApp /r /d y | Out-Null
  & icacls.exe $edgeApp /grant '*S-1-5-32-544:F' /t /q | Out-Null
  Remove-Item $edgeApp -Recurse -Force -ErrorAction SilentlyContinue
  if(-not (Test-Path $edgeExe)){ $lines+='Pasta do navegador Edge removida à força.' }
}
if(Test-Path $edgeExe){
  # Sem reiniciar: renomear a pasta costuma funcionar mesmo com arquivo
  # em uso. O Edge some do caminho oficial na hora; a pasta renomeada
  # é apagada no próximo logon pela tarefa, sem travar ninguém.
  $renomeada="$edgeDir\Application.removido-covil"
  if(Test-Path $renomeada){ $renomeada="$edgeDir\Application.removido-covil-$(Get-Date -Format yyyyMMddHHmmss)" }
  Stop-Process -Name msedge,MicrosoftEdgeUpdate -Force -ErrorAction SilentlyContinue
  Rename-Item $edgeApp $renomeada -ErrorAction SilentlyContinue
  if(-not (Test-Path $edgeExe)){
    Remove-Item 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Microsoft Edge' -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Microsoft Edge' -Recurse -Force -ErrorAction SilentlyContinue
    $cmd="Remove-Item '$renomeada' -Recurse -Force -ErrorAction SilentlyContinue; Unregister-ScheduledTask -TaskName 'CovilLimparEdge' -Confirm:`$false -ErrorAction SilentlyContinue"
    $action=New-ScheduledTaskAction -Execute 'powershell.exe' -Argument "-NoProfile -WindowStyle Hidden -Command `"$cmd`""
    $trigger=New-ScheduledTaskTrigger -AtLogOn
    $principal=New-ScheduledTaskPrincipal -UserId 'SYSTEM' -RunLevel Highest
    Register-ScheduledTask -TaskName 'CovilLimparEdge' -Action $action -Trigger $trigger -Principal $principal -Force | Out-Null
    Unregister-ScheduledTask -TaskName 'CovilRemoverEdge' -Confirm:$false -ErrorAction SilentlyContinue
    Restaurar-AtualizadorWebView2
    $lines+="Resultado: Microsoft Edge removido SEM reiniciar. A pasta foi renomeada para '$renomeada' e será apagada sozinha no próximo logon (só libera o espaço depois; o navegador já não existe)."
    $lines+='Confira na aba Desinstalar (Atualizar lista): o Edge não está mais lá.'
    $lines -join "`n"
    return
  }
  # Nem renomear deu: aí sim, remoção no próximo logon.

  # para o próximo logon, como SYSTEM, antes de qualquer programa
  # segurar a pasta. A tarefa se apaga sozinha depois de rodar.
  $cmd="Stop-Service edgeupdate,edgeupdatem -Force -ErrorAction SilentlyContinue; Stop-Process -Name msedge,MicrosoftEdgeUpdate -Force -ErrorAction SilentlyContinue; takeown.exe /f '$edgeApp' /r /d y | Out-Null; icacls.exe '$edgeApp' /grant '*S-1-5-32-544:F' /t /q | Out-Null; Remove-Item '$edgeApp' -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Microsoft Edge' -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Microsoft Edge' -Recurse -Force -ErrorAction SilentlyContinue; Set-Service edgeupdate -StartupType Automatic -ErrorAction SilentlyContinue; Set-Service edgeupdatem -StartupType Manual -ErrorAction SilentlyContinue; Get-ScheduledTask -TaskName 'MicrosoftEdgeUpdateTaskMachine*' -ErrorAction SilentlyContinue | Enable-ScheduledTask | Out-Null; Unregister-ScheduledTask -TaskName 'CovilRemoverEdge' -Confirm:`$false -ErrorAction SilentlyContinue"
  $action=New-ScheduledTaskAction -Execute 'powershell.exe' -Argument "-NoProfile -WindowStyle Hidden -Command `"$cmd`""
  $trigger=New-ScheduledTaskTrigger -AtLogOn
  $principal=New-ScheduledTaskPrincipal -UserId 'SYSTEM' -RunLevel Highest
  Register-ScheduledTask -TaskName 'CovilRemoverEdge' -Action $action -Trigger $trigger -Principal $principal -Force | Out-Null
  $lines+='A pasta do Edge está em uso e não apagou com o Windows aberto. Remoção agendada para o próximo logon (tarefa CovilRemoverEdge, roda uma vez e se apaga).'
  $lines+='>>> REINICIE O PC e faça login: o Edge some nessa entrada. Depois abra o Otimizador e confira na aba Desinstalar.'
} else {
  Remove-Item 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Microsoft Edge' -Recurse -Force -ErrorAction SilentlyContinue
  Remove-Item 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Microsoft Edge' -Recurse -Force -ErrorAction SilentlyContinue
  Restaurar-AtualizadorWebView2
  $lines+='Resultado: Microsoft Edge removido e retorno automático travado.'
  $lines+='Aviso honesto: atualização grande de recursos do Windows pode ignorar a trava e trazer o Edge de volta. Se voltar, um clique neste botão resolve de novo.'
}
$lines -join "`n"
"#;

const TEMPERATURES_PS: &str = r#"
$ErrorActionPreference='SilentlyContinue'
$lines=@('🌡 Temperaturas e sensores:')
$cpu=Get-CimInstance Win32_Processor | Select-Object -First 1
$lines+="CPU: $($cpu.Name.Trim()) · clock atual $($cpu.CurrentClockSpeed) MHz de $($cpu.MaxClockSpeed) MHz · uso $($cpu.LoadPercentage)%"
$zona=Get-CimInstance -Namespace root/wmi -ClassName MSAcpi_ThermalZoneTemperature | Select-Object -First 1
if($zona){ $lines+="Temperatura da zona térmica (placa/CPU): $([math]::Round($zona.CurrentTemperature/10-273.15)) °C" }
else{ $lines+='Temperatura da CPU: o Windows não expõe esse sensor neste PC sem programa de monitoramento (HWiNFO/LibreHardwareMonitor). Não vou inventar número.' }
$nvidia=Get-Command nvidia-smi -ErrorAction SilentlyContinue
if($nvidia){
  $g=& nvidia-smi --query-gpu=name,temperature.gpu,utilization.gpu,memory.used,memory.total --format=csv,noheader
  $lines+="GPU NVIDIA: $g"
} else {
  $gpu=Get-CimInstance Win32_VideoController | Sort-Object AdapterRAM -Descending | Select-Object -First 1
  $uso=$null
  try{
    $uso=[math]::Round(((Get-Counter '\GPU Engine(*engtype_3D)\Utilization Percentage').CounterSamples | Measure-Object CookedValue -Sum).Sum)
  }catch{}
  if($null -ne $uso){ $lines+="GPU: $($gpu.Name) · uso 3D $uso%" } else { $lines+="GPU: $($gpu.Name)" }
  $lines+='Temperatura da GPU AMD/Intel: o Windows também não expõe sem o software do fabricante (AMD Software/Adrenalin mostra na aba Desempenho).'
}
try{
  Get-PhysicalDisk | ForEach-Object {
    $rel=$_ | Get-StorageReliabilityCounter
    if($rel.Temperature){ $lines+="Disco $($_.FriendlyName): $($rel.Temperature) °C" }
  }
}catch{}
$lines -join "`n"
"#;

/// Executa uma ação pelo ID e devolve a linha de registro para a interface.
/// Primeira linha útil do erro, sem o despejo técnico do PowerShell.
fn short_error(error: &str) -> String {
    let line = error
        .lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .unwrap_or("erro desconhecido");
    // "Set-DnsClientServerAddress : Acesso a um recurso..." -> só a parte útil
    let cleaned = match line.split_once(" : ") {
        Some((_, rest)) if rest.len() > 10 => rest,
        _ => line,
    };
    cleaned.chars().take(220).collect()
}

/// Ações que só funcionam como administrador. Sem elevação, o app pede
/// UAC na hora em vez de devolver "Acesso negado" (foi o erro do DNS).
fn action_needs_admin(id: &str) -> bool {
    matches!(
        id,
        "dns_cloudflare"
            | "dns_auto"
            | "net_optimize"
            | "net_restore"
            | "net_driver"
            | "hags_on"
            | "restore_point"
            | "clean_deep"
            | "windows_update_pause"
            | "winget_upgrade_all"
    )
}

/// Roda uma ação no ajudante elevado do próprio app e traz o resultado.
fn run_elevated_action(id: &str) -> String {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => return format!("✗ Não consegui localizar o próprio app: {e}"),
    };
    let result_file = std::env::temp_dir().join(format!(
        "otimizador-covil-acao-{}.txt",
        std::process::id()
    ));
    let script = format!(
        "$p=Start-Process -FilePath {} -ArgumentList '--executar-acao',{},{} -Verb RunAs -Wait -PassThru -WindowStyle Hidden; \"codigo=$($p.ExitCode)\"",
        ps_quote(&exe.to_string_lossy()),
        ps_quote(id),
        ps_quote(&result_file.to_string_lossy())
    );
    match run_ps(&script) {
        Ok(_) => {
            let message = std::fs::read_to_string(&result_file)
                .unwrap_or_else(|_| "✗ O ajudante elevado não devolveu resultado.".into());
            let _ = std::fs::remove_file(&result_file);
            message
        }
        Err(e) => format!(
            "✗ Precisa de administrador e o pedido foi recusado/cancelado: {}",
            short_error(&e)
        ),
    }
}

/// Modo ajudante elevado: --executar-acao <id> <arquivo-resultado>
fn action_helper_mode() -> bool {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 || args[1] != "--executar-acao" {
        return false;
    }
    let result = do_action(&args[2]);
    let _ = std::fs::write(&args[3], result);
    true
}

// ---------------------------------------------------------------------------
// Rede (v1.6.5): diagnóstico, otimização reversível e driver automático.
// Scripts PowerShell embutidos; mesma lógica do pacote Rede do Covil.
// ---------------------------------------------------------------------------

const NET_COMMON_PS: &str = r##"
$ErrorActionPreference='Continue'
function Get-AdaptadorRede {
  $a = Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object Status -eq 'Up' |
    Sort-Object ReceiveLinkSpeed -Descending | Select-Object -First 1
  if (-not $a) { throw 'Nenhum adaptador de rede ativo encontrado.' }
  return $a
}
function Get-DriverRede($a) {
  $base = $a.InterfaceDescription -replace ' #\d+$',''
  Get-CimInstance Win32_PnPSignedDriver -ErrorAction SilentlyContinue |
    Where-Object { $_.DeviceClass -eq 'NET' -and $_.DeviceName -like "$base*" } |
    Select-Object -First 1
}
function Ping-Resumo($alvo,$rotulo) {
  $r = Test-Connection -ComputerName $alvo -Count 10 -ErrorAction SilentlyContinue
  $t = @($r | ForEach-Object { $_.ResponseTime })
  if ($t.Count -eq 0) { return "$rotulo ($alvo): sem resposta" }
  $media = [math]::Round(($t | Measure-Object -Average).Average,1)
  $perda = [math]::Round(((10-$t.Count)/10)*100,0)
  return "$rotulo ($alvo): media $media ms, perda $perda%"
}
"##;

const NET_DIAG_PS: &str = r##"
$a = Get-AdaptadorRede
$link = [math]::Round($a.ReceiveLinkSpeed/1000000,0)
"Adaptador: $($a.Name) ($($a.InterfaceDescription))"
"Link negociado: $link Mbps"
if ($link -lt 1000) { '>> Abaixo de 1 Gbps: cabo, porta do roteador/switch ou duplex. Nenhum ajuste passa desse teto.' }
$drv = Get-DriverRede $a
if ($drv) {
  $idade = [math]::Round(((Get-Date)-$drv.DriverDate).TotalDays/365,1)
  "Driver: $($drv.DriverProviderName) $($drv.DriverVersion), de $($drv.DriverDate.ToString('dd/MM/yyyy')) ($idade anos)"
  if ($drv.DriverProviderName -match 'Microsoft' -or $idade -ge 2) { '>> Driver generico/antigo: use o botao Driver de rede para buscar o oficial.' }
}
$ip = Get-NetIPConfiguration -InterfaceAlias $a.Name
"IPv4: $($ip.IPv4Address.IPAddress) | Gateway: $($ip.IPv4DefaultGateway.NextHop)"
"DNS: $($ip.DNSServer.ServerAddresses -join ', ')"
$iface = Get-NetIPInterface -InterfaceAlias $a.Name -AddressFamily IPv4
"DHCP: $($iface.Dhcp) | MTU: $($iface.NlMtu)"
$stats = Get-NetAdapterStatistics -Name $a.Name -ErrorAction SilentlyContinue
if ($stats) { "Erros de pacote: entrada $($stats.ReceivedPacketErrors), saida $($stats.OutboundPacketErrors)" }
Get-NetAdapterAdvancedProperty -Name $a.Name -ErrorAction SilentlyContinue |
  Where-Object { $_.DisplayName -match 'Flow Control|Interrupt Moderation|Energy|Green|Large Send|Speed.*Duplex|Jumbo' } |
  ForEach-Object { "  $($_.DisplayName) = $($_.DisplayValue)" }
if ($ip.IPv4DefaultGateway.NextHop) { Ping-Resumo $ip.IPv4DefaultGateway.NextHop 'Gateway' }
Ping-Resumo '1.1.1.1' 'Cloudflare'
"##;

const NET_OPTIMIZE_PS: &str = r##"
$a = Get-AdaptadorRede
$nome = $a.Name
$dir = Join-Path $env:LOCALAPPDATA 'OtimizadorDoCovil'
New-Item -ItemType Directory -Path $dir -Force | Out-Null
$backupPath = Join-Path $dir 'rede-backup.json'
$props = Get-NetAdapterAdvancedProperty -Name $nome -ErrorAction SilentlyContinue
$pm = Get-NetAdapterPowerManagement -Name $nome -ErrorAction SilentlyContinue
$rss = Get-NetAdapterRss -Name $nome -ErrorAction SilentlyContinue
$rsc = Get-NetAdapterRsc -Name $nome -ErrorAction SilentlyContinue
$qos = Get-NetAdapterBinding -Name $nome -ComponentID ms_pacer -ErrorAction SilentlyContinue
$tcp = Get-NetTCPSetting -SettingName InternetCustom -ErrorAction SilentlyContinue
$iface = Get-NetIPInterface -InterfaceAlias $nome -AddressFamily IPv4
$bk = [ordered]@{
  adaptador = $nome
  propriedades = @()
  powerMgmt = if ($pm) { "$($pm.AllowComputerToTurnOffDevice)" } else { $null }
  rss = if ($rss) { [bool]$rss.Enabled } else { $null }
  rsc = if ($rsc) { [bool]($rsc.IPv4Enabled -or $rsc.IPv6Enabled) } else { $null }
  qos = if ($qos) { [bool]$qos.Enabled } else { $null }
  autotuning = if ($tcp) { "$($tcp.AutoTuningLevelLocal)" } else { $null }
  mtu = $iface.NlMtu
}
$bk | ConvertTo-Json -Depth 5 | Set-Content $backupPath -Encoding UTF8
$mudancas = @()
$regras = @(
  @{ P='Energy Efficient|Green Ethernet|Power Saving|EEE'; D='Disabled|Desativado|Off' },
  @{ P='Jumbo'; D='Disabled|Desativado|Off' },
  @{ P='Large Send Offload|LSO'; D='Disabled|Desativado|Off' },
  @{ P='Speed.*Duplex'; D='Auto' },
  @{ P='Flow Control'; D='Disabled|Desativado|Off' },
  @{ P='^Interrupt Moderation$'; D='Disabled|Desativado|Off' }
)
foreach ($regra in $regras) {
  foreach ($p in @($props)) {
    if ($p.DisplayName -notmatch $regra.P) { continue }
    if ($p.DisplayValue -match $regra.D) { continue }
    $idx = -1
    for ($i=0; $i -lt @($p.ValidDisplayValues).Count; $i++) {
      if ($p.ValidDisplayValues[$i] -match $regra.D) { $idx = $i; break }
    }
    if ($idx -lt 0) { continue }
    $bk.propriedades += [ordered]@{ nome=$p.DisplayName; keyword=$p.RegistryKeyword; valor="$($p.RegistryValue)"; display=$p.DisplayValue }
    $bk | ConvertTo-Json -Depth 5 | Set-Content $backupPath -Encoding UTF8
    try {
      Set-NetAdapterAdvancedProperty -Name $nome -RegistryKeyword $p.RegistryKeyword -RegistryValue @($p.ValidRegistryValues)[$idx] -ErrorAction Stop
      $mudancas += "$($p.DisplayName): '$($p.DisplayValue)' -> '$($p.ValidDisplayValues[$idx])'"
    } catch { "Falha em $($p.DisplayName): $($_.Exception.Message)" }
  }
}
if ($pm -and $pm.AllowComputerToTurnOffDevice -eq 'Enabled') {
  try { Set-NetAdapterPowerManagement -Name $nome -AllowComputerToTurnOffDevice Disabled -ErrorAction Stop; $mudancas += 'Windows proibido de desligar a placa de rede' } catch {}
}
if ($rss -and -not $rss.Enabled) { try { Enable-NetAdapterRss -Name $nome -ErrorAction Stop; $mudancas += 'RSS ligado' } catch {} }
if ($rsc -and ($rsc.IPv4Enabled -or $rsc.IPv6Enabled)) { try { Disable-NetAdapterRsc -Name $nome -ErrorAction Stop; $mudancas += 'RSC desligado' } catch {} }
if ($qos -and -not $qos.Enabled) { try { Enable-NetAdapterBinding -Name $nome -ComponentID ms_pacer -ErrorAction Stop; $mudancas += 'QoS ligado' } catch {} }
if ($tcp -and $tcp.AutoTuningLevelLocal -ne 'Normal') {
  try { Set-NetTCPSetting -SettingName InternetCustom -AutoTuningLevelLocal Normal -ErrorAction Stop; $mudancas += "Autotuning TCP: $($tcp.AutoTuningLevelLocal) -> Normal" } catch {}
}
if ($mudancas.Count -eq 0) { 'Nenhum ajuste necessario: a rede ja estava configurada certo.' }
else { $mudancas | ForEach-Object { "Alterado: $_" } }
"Backup para restaurar: $backupPath"
for ($i=0; $i -lt 30; $i++) {
  Start-Sleep -Seconds 1
  $a2 = Get-NetAdapter -Name $nome -ErrorAction SilentlyContinue
  if ($a2 -and $a2.Status -eq 'Up') { break }
}
$a2 = Get-NetAdapter -Name $nome -ErrorAction SilentlyContinue
if ($a2) { "Link agora: $([math]::Round($a2.ReceiveLinkSpeed/1000000,0)) Mbps" }
$gw = (Get-NetIPConfiguration -InterfaceAlias $nome).IPv4DefaultGateway.NextHop
if ($gw) { Ping-Resumo $gw 'Gateway' }
Ping-Resumo '1.1.1.1' 'Cloudflare'
"##;

const NET_RESTORE_PS: &str = r##"
$backupPath = Join-Path $env:LOCALAPPDATA 'OtimizadorDoCovil\rede-backup.json'
if (-not (Test-Path $backupPath)) { throw 'Nenhum backup de rede encontrado. Rode Otimizar rede antes.' }
$bk = Get-Content $backupPath -Raw | ConvertFrom-Json
$nome = $bk.adaptador
foreach ($p in @($bk.propriedades)) {
  try { Set-NetAdapterAdvancedProperty -Name $nome -RegistryKeyword $p.keyword -RegistryValue $p.valor -ErrorAction Stop; "$($p.nome) voltou para '$($p.display)'" } catch { "Falha em $($p.nome)" }
}
if ($bk.powerMgmt) { try { Set-NetAdapterPowerManagement -Name $nome -AllowComputerToTurnOffDevice $bk.powerMgmt -ErrorAction Stop } catch {} }
if ($null -ne $bk.rss) { try { if ($bk.rss) { Enable-NetAdapterRss -Name $nome } else { Disable-NetAdapterRss -Name $nome } } catch {} }
if ($null -ne $bk.rsc) { try { if ($bk.rsc) { Enable-NetAdapterRsc -Name $nome } else { Disable-NetAdapterRsc -Name $nome } } catch {} }
if ($null -ne $bk.qos) { try { if ($bk.qos) { Enable-NetAdapterBinding -Name $nome -ComponentID ms_pacer } else { Disable-NetAdapterBinding -Name $nome -ComponentID ms_pacer } } catch {} }
if ($bk.autotuning) { try { Set-NetTCPSetting -SettingName InternetCustom -AutoTuningLevelLocal $bk.autotuning -ErrorAction Stop } catch {} }
if ($bk.mtu) { try { Set-NetIPInterface -InterfaceAlias $nome -AddressFamily IPv4 -NlMtu ([int]$bk.mtu) -ErrorAction Stop } catch {} }
'Rede restaurada para os valores do backup.'
$gw = (Get-NetIPConfiguration -InterfaceAlias $nome).IPv4DefaultGateway.NextHop
if ($gw) { Ping-Resumo $gw 'Gateway' }
"##;

const NET_DRIVER_PS: &str = r##"
$a = Get-AdaptadorRede
$drv = Get-DriverRede $a
$placa = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$os = Get-CimInstance Win32_OperatingSystem
"Maquina: $($placa.Manufacturer) $($placa.Product) | $($os.Caption) build $($os.BuildNumber)"
if ($drv) { "Driver de rede instalado: $($drv.DriverProviderName) $($drv.DriverVersion), de $($drv.DriverDate.ToString('dd/MM/yyyy'))" }

function Instalar-PacoteDriver($arquivoZip, $origem) {
  $destino = Join-Path $env:TEMP ('covil-driver-' + (Get-Date -Format 'HHmmss'))
  Expand-Archive -Path $arquivoZip -DestinationPath $destino -Force
  $infs = Get-ChildItem -Path $destino -Recurse -File -Filter '*.inf' -ErrorAction SilentlyContinue
  if (-not $infs) { throw 'Nenhum .inf dentro do pacote. Instalacao abortada.' }
  try {
    Enable-ComputerRestore -Drive $env:SystemDrive -ErrorAction SilentlyContinue
    Checkpoint-Computer -Description 'Otimizador do Covil - antes do driver de rede' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop
    'Ponto de restauracao criado.'
  } catch { 'Ponto de restauracao nao criado (limite do Windows ou protecao desligada).' }
  if ($drv -and $drv.InfName) {
    $pastaAntigo = Join-Path $env:LOCALAPPDATA 'OtimizadorDoCovil\driver-antigo'
    New-Item -ItemType Directory -Path $pastaAntigo -Force | Out-Null
    & pnputil.exe /export-driver $drv.InfName $pastaAntigo | Out-Null
    "Driver atual exportado para $pastaAntigo"
  }
  "Pacote extraido com $($infs.Count) arquivo(s) .inf: $(($infs | ForEach-Object Name) -join ', ')"
  'Instalando o driver (pnputil, so entra se casar com o hardware)... a conexao cai por alguns segundos.'
  $saida = & pnputil.exe /add-driver "$destino\*.inf" /subdirs /install 2>&1 | Out-String
  "pnputil (codigo $LASTEXITCODE):"
  $saida.Trim()
  $drvMeio = Get-DriverRede (Get-AdaptadorRede)
  if ($drv -and $drvMeio -and $drvMeio.DriverVersion -eq $drv.DriverVersion) {
    'pnputil nao trocou o driver ativo. Tentando o instalador do proprio pacote...'
    $setup = Get-ChildItem -Path $destino -Recurse -File -Filter '*.exe' -ErrorAction SilentlyContinue |
      Where-Object { $_.Name -match 'setup|install' } | Select-Object -First 1
    if ($setup) {
      $assinatura = Get-AuthenticodeSignature -FilePath $setup.FullName -ErrorAction SilentlyContinue
      if ($assinatura -and $assinatura.Status -eq 'Valid' -and $assinatura.SignerCertificate.Subject -match 'Realtek|ASUSTeK|ASUS') {
        "Instalador do pacote: $($setup.Name) (assinatura conferida)"
        $proc = Start-Process -FilePath $setup.FullName -ArgumentList '/s' -Wait -PassThru -WorkingDirectory $setup.DirectoryName
        "Instalador terminou (codigo $($proc.ExitCode))."
      } else {
        "Instalador do pacote sem assinatura valida ($($assinatura.Status)); nao executei."
      }
    } else {
      'Pacote sem instalador .exe; so o caminho pnputil.'
    }
    'Reiniciando o adaptador para amarrar o driver novo...'
    try { Restart-NetAdapter -Name $a.Name -ErrorAction Stop } catch { "Restart-NetAdapter falhou: $($_.Exception.Message)" }
  }
  for ($i=0; $i -lt 30; $i++) {
    Start-Sleep -Seconds 1
    $a2 = Get-NetAdapter -Name $a.Name -ErrorAction SilentlyContinue
    if ($a2 -and $a2.Status -eq 'Up') { break }
  }
  $drvNovo = Get-DriverRede (Get-AdaptadorRede)
  if ($drvNovo) {
    "Driver agora: $($drvNovo.DriverProviderName) $($drvNovo.DriverVersion), de $($drvNovo.DriverDate.ToString('dd/MM/yyyy'))"
    if ($drv -and $drvNovo.DriverVersion -eq $drv.DriverVersion) {
      'A versao nao mudou: o pacote pode nao casar com este hardware, ou precisa reiniciar o PC.'
    } else {
      "Driver de rede atualizado com sucesso ($origem)."
    }
  }
  $gw = (Get-NetIPConfiguration -InterfaceAlias $a.Name).IPv4DefaultGateway.NextHop
  if ($gw) { Ping-Resumo $gw 'Gateway' }
  Ping-Resumo '1.1.1.1' 'Cloudflare'
  'Se piorar: Gerenciador de Dispositivos > adaptador de rede > Driver > Reverter Driver.'
}

# 1) Placa ASUS: consulta a API oficial pelo modelo exato e baixa direto, sem captcha.
if ($placa.Manufacturer -match 'ASUS|ASUSTeK') {
  $modelo = $placa.Product.Trim()
  $osid = if ([int]$os.BuildNumber -ge 22000) { 52 } else { 45 }
  $api = 'https://www.asus.com/support/api/product.asmx/GetPDDrivers?website=global&model=' +
         [uri]::EscapeDataString($modelo) + '&osid=' + $osid
  "Consultando a ASUS pelo modelo '$modelo' (Windows $(if ($osid -eq 52) {'11'} else {'10'}))..."
  try {
    $resp = Invoke-RestMethod -Uri $api -TimeoutSec 30 -Headers @{ 'User-Agent' = 'Mozilla/5.0' }
    $lan = $resp.Result.Obj | Where-Object { $_.Name -eq 'LAN' } | Select-Object -First 1
    $arquivos = @($lan.Files | Where-Object { $_.DownloadUrl.Global -match '\.zip' } |
                  Sort-Object ReleaseDate -Descending)
    if ($arquivos.Count -eq 0) { throw 'A ASUS nao listou driver LAN para este modelo/sistema.' }
    $cand = $arquivos[0]
    "Mais novo na ASUS: $($cand.Title) (versao $($cand.Version), $($cand.ReleaseDate), $($cand.FileSize))"
    $desatualizado = $false
    if (-not $drv) { $desatualizado = $true }
    elseif ($drv.DriverProviderName -match 'Microsoft') { $desatualizado = $true }
    else {
      try { if ([version]$drv.DriverVersion -lt [version]$cand.Version) { $desatualizado = $true } }
      catch { if (((Get-Date) - $drv.DriverDate).TotalDays -gt 730) { $desatualizado = $true } }
    }
    if (-not $desatualizado) { 'Driver de rede ja esta na versao mais nova da ASUS. Nada a fazer.'; return }
    'Baixando o pacote oficial da ASUS...'
    $url = $cand.DownloadUrl.Global -replace ' ', '%20'
    $zip = Join-Path $env:TEMP ('covil-lan-' + (Get-Date -Format 'HHmmss') + '.zip')
    Invoke-WebRequest -Uri $url -OutFile $zip -TimeoutSec 300 -Headers @{ 'User-Agent' = 'Mozilla/5.0' }
    $tam = (Get-Item $zip).Length
    if ($tam -lt 1MB) { throw "Download veio pequeno demais ($tam bytes). Abortado." }
    "Baixado: $([math]::Round($tam/1MB,1)) MB"
    if ($cand.sha256) {
      $hash = (Get-FileHash $zip -Algorithm SHA256).Hash
      if ($hash -ne $cand.sha256) { throw 'SHA-256 nao confere com o publicado pela ASUS. Instalacao abortada.' }
      'SHA-256 conferido com o publicado pela ASUS.'
    }
    Instalar-PacoteDriver $zip 'ASUS oficial'
    return
  } catch {
    "Busca automatica na ASUS falhou: $($_.Exception.Message)"
    'Tentando o plano B (instalador ja baixado / pagina da Realtek)...'
  }
} else {
  "Placa $($placa.Manufacturer) nao e ASUS: download automatico por API ainda nao cobre esta marca."
}

# 2) Plano B: instalador ja presente nos Downloads (assinatura conferida).
$pastas = @((Join-Path $env:USERPROFILE 'Downloads'), (Join-Path $env:USERPROFILE 'Desktop'))
$arquivo = $null
foreach ($p in $pastas) {
  if (Test-Path $p) {
    $achado = Get-ChildItem -Path $p -File -ErrorAction SilentlyContinue |
      Where-Object { $_.Extension -in '.zip','.exe' -and $_.LastWriteTime -gt (Get-Date).AddHours(-6) -and $_.Name -match 'Realtek|Install|NDIS|GbE|LAN' } |
      Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($achado -and (-not $arquivo -or $achado.LastWriteTime -gt $arquivo.LastWriteTime)) { $arquivo = $achado }
  }
}
if ($arquivo -and $arquivo.Extension -eq '.zip') {
  "Arquivo encontrado: $($arquivo.FullName)"
  Instalar-PacoteDriver $arquivo.FullName 'arquivo local'
  return
}
if ($arquivo) {
  $assinatura = Get-AuthenticodeSignature -FilePath $arquivo.FullName -ErrorAction SilentlyContinue
  if (-not $assinatura -or $assinatura.Status -ne 'Valid' -or $assinatura.SignerCertificate.Subject -notmatch 'Realtek|ASUSTeK|ASUS') {
    throw "Assinatura do instalador nao confere ($($assinatura.Status)). Instalacao abortada por seguranca."
  }
  "Assinatura conferida: $($assinatura.SignerCertificate.Subject)"
  try {
    Enable-ComputerRestore -Drive $env:SystemDrive -ErrorAction SilentlyContinue
    Checkpoint-Computer -Description 'Otimizador do Covil - antes do driver de rede' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop
  } catch {}
  $proc = Start-Process -FilePath $arquivo.FullName -ArgumentList '/s' -Wait -PassThru
  "Instalador terminou (codigo $($proc.ExitCode))."
  $drvNovo = Get-DriverRede (Get-AdaptadorRede)
  if ($drvNovo) { "Driver agora: $($drvNovo.DriverProviderName) $($drvNovo.DriverVersion), de $($drvNovo.DriverDate.ToString('dd/MM/yyyy'))" }
  return
}
Start-Process 'https://www.realtek.com/Download/List?cate_id=584'
'Abri a pagina oficial da Realtek. Baixe a linha Win10/Win11 NDIS - Not Support Power Saving e clique neste botao de novo.'
"##;

fn net_action(script: &str) -> String {
    let full = format!("{NET_COMMON_PS}\n{script}");
    match run_ps(&full) {
        Ok(out) => out,
        Err(e) => format!("✗ Rede: {}", short_error(&e)),
    }
}

fn do_action(id: &str) -> String {
    let ok = |title: &str, msg: &str| format!("✓ {title}: {msg}");
    let fail = |title: &str, msg: &str| format!("✗ {title}: {}", short_error(msg));
    match id {
        "clean_temp" => clean_temp(),
        "empty_recycle" => match run_ps("Clear-RecycleBin -Force -ErrorAction Stop; 'ok'") {
            Ok(_) => ok("Lixeira esvaziada", "pronto."),
            Err(e) => fail("Lixeira", &e),
        },
        "flush_dns" => match run_cmd("ipconfig", &["/flushdns"]) {
            Ok(_) => ok("Cache de DNS limpo", "ajuda quando site/jogo não resolve o endereço."),
            Err(e) => fail("DNS", &e),
        },
        "ping_test" => match run_cmd("ping", &["-n", "4", "8.8.8.8"]) {
            Ok(out) => format!("✓ Teste de rede (perda de pacotes = problema de conexão, não de otimização):\n{out}"),
            Err(e) => fail("Teste de rede", &e),
        },
        "power_high" => match set_power("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c") {
            Ok(_) => ok("Alto desempenho ligado", "bom para jogo e live; consome mais energia."),
            Err(e) => fail("Energia", &e),
        },
        "power_balanced" => match set_power("381b4222-f694-41f0-9685-ff5bb260df2e") {
            Ok(_) => ok("Plano Equilibrado", "padrão recomendado do Windows."),
            Err(e) => fail("Energia", &e),
        },
        "game_mode_on" => {
            let a = reg_dword(r"HKCU\Software\Microsoft\GameBar", "AllowAutoGameMode", 1);
            let b = reg_dword(r"HKCU\Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
            match (a, b) {
                (Ok(_), Ok(_)) => ok("Modo de Jogo ligado", "o Windows prioriza o jogo e segura atualizações em segundo plano."),
                (Err(e), _) | (_, Err(e)) => fail("Modo de Jogo", &e),
            }
        }
        "transparency_off" => match reg_dword(
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
            0,
        ) {
            Ok(_) => ok("Transparência desligada", "menos efeito visual, um pouco menos de carga na GPU. Reversível aqui."),
            Err(e) => fail("Transparência", &e),
        },
        "transparency_on" => match reg_dword(
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
            1,
        ) {
            Ok(_) => ok("Transparência ligada", "visual padrão de volta."),
            Err(e) => fail("Transparência", &e),
        },
        "visual_performance" => match reg_dword(
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
            "VisualFXSetting",
            2,
        ) {
            Ok(_) => ok("Efeitos visuais reduzidos", "ajustado para desempenho; alguns efeitos mudam após sair e entrar de novo."),
            Err(e) => fail("Efeitos visuais", &e),
        },
        "visual_default" => match reg_dword(
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
            "VisualFXSetting",
            0,
        ) {
            Ok(_) => ok("Efeitos visuais no padrão", "o Windows volta a decidir."),
            Err(e) => fail("Efeitos visuais", &e),
        },
        "modo_live" => {
            let steps: Vec<String> = ["power_high", "game_mode_on", "transparency_off", "flush_dns"]
                .iter()
                .map(|s| do_action(s))
                .collect();
            format!("Modo Live aplicado:\n{}", steps.join("\n"))
        }
        "reverter_live" => {
            let steps: Vec<String> = ["power_balanced", "transparency_on"]
                .iter()
                .map(|s| do_action(s))
                .collect();
            format!(
                "Modo Live revertido (Modo de Jogo fica ligado, não prejudica o uso normal):\n{}",
                steps.join("\n")
            )
        }
        "restore_point" => match run_ps(
            "Enable-ComputerRestore -Drive $env:SystemDrive; Checkpoint-Computer -Description 'Antes da otimizacao do Covil' -RestorePointType MODIFY_SETTINGS; 'ok'",
        ) {
            Ok(_) => ok("Ponto de restauração criado", "dá para voltar o Windows a este estado se algo der errado."),
            Err(e) => fail(
                "Ponto de restauração",
                &format!("normalmente é falta de administrador ou Proteção do Sistema desligada. Rode o app como administrador e tente de novo. {e}"),
            ),
        },
        "restart_admin" => {
            // Reabre o próprio app elevado: aí o ponto de restauração
            // automático da abertura consegue ser criado.
            let exe = std::env::current_exe()
                .map(|p| p.to_string_lossy().replace('\'', "''"))
                .unwrap_or_default();
            if exe.is_empty() {
                fail("Administrador", "não consegui localizar o programa para reabrir.")
            } else {
                match run_ps(&format!("Start-Process -FilePath '{exe}' -Verb RunAs")) {
                    Ok(_) => ok("Reabrindo como administrador", "aprove o pedido do Windows; esta janela vai fechar e a nova já cria o ponto de restauração."),
                    Err(e) => fail("Administrador", &format!("o pedido foi recusado ou cancelado. {e}")),
                }
            }
        }
        "sfc" => match run_ps("Start-Process powershell -Verb RunAs -ArgumentList '-NoExit','-Command','sfc /scannow'") {
            Ok(_) => ok("Verificação aberta", "aprove o pedido de administrador; o SFC demora alguns minutos."),
            Err(e) => fail("Verificação do Windows", &e),
        },
        "open_startup" => match open_target("ms-settings:startupapps") {
            Ok(()) => ok("Apps de inicialização abertos", "desligue só o que você reconhece. Na dúvida, não desligue."),
            Err(e) => fail("Inicialização", &e),
        },
        "open_storage" => match open_target("ms-settings:storagesense") {
            Ok(()) => ok("Armazenamento aberto", "use o Sensor de Armazenamento do próprio Windows."),
            Err(e) => fail("Armazenamento", &e),
        },
        "open_update" => match open_target("ms-settings:windowsupdate") {
            Ok(()) => ok("Windows Update aberto", "sistema e driver atualizados valem mais que 'otimizador milagroso'."),
            Err(e) => fail("Windows Update", &e),
        },
        "open_focus" => match open_target("ms-settings:quiethours") {
            Ok(()) => ok("Não perturbe aberto", "ative antes da live para notificação não aparecer na tela."),
            Err(e) => fail("Não perturbe", &e),
        },
        "open_task_manager" => match spawn_tool("taskmgr.exe", &[]) {
            Ok(()) => ok("Gerenciador de Tarefas aberto", "veja quem come CPU, memória e disco antes de culpar o Windows."),
            Err(e) => fail("Gerenciador de Tarefas", &e),
        },
        "open_disk_cleanup" => match spawn_tool("cleanmgr.exe", &[]) {
            Ok(()) => ok("Limpeza de Disco aberta", "ferramenta oficial para arquivos de sistema antigos."),
            Err(e) => fail("Limpeza de Disco", &e),
        },
        "open_defrag" => match spawn_tool("dfrgui.exe", &[]) {
            Ok(()) => ok("Otimizar unidades aberto", "em SSD é TRIM automático; em HD, desfragmentação. Não force toda hora."),
            Err(e) => fail("Otimizar unidades", &e),
        },
        "dvr_off" => {
            let a = reg_dword(r"HKCU\System\GameConfigStore", "GameDVR_Enabled", 0);
            let b = reg_dword(
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AppCaptureEnabled",
                0,
            );
            match (a, b) {
                (Ok(_), Ok(_)) => ok("Gravação em segundo plano desligada", "a Barra de Jogo para de gravar o tempo todo e liberar CPU/GPU para o jogo e a live."),
                (Err(e), _) | (_, Err(e)) => fail("Gravação em segundo plano", &e),
            }
        }
        "mouse_accel_off" => {
            let mut last_err = String::new();
            for name in ["MouseSpeed", "MouseThreshold1", "MouseThreshold2"] {
                if let Err(e) = reg_string(r"HKCU\Control Panel\Mouse", name, "0") {
                    last_err = e;
                }
            }
            if last_err.is_empty() {
                ok("Aceleração do mouse desligada", "mira 1:1, do jeito que jogo de tiro pede. Vale por completo ao sair e entrar de novo no Windows.")
            } else {
                fail("Aceleração do mouse", &last_err)
            }
        }
        "hags_on" => match reg_dword(
            r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "HwSchMode",
            2,
        ) {
            Ok(_) => ok("Agendamento de GPU (HAGS) ligado", "só passa a valer depois de reiniciar o PC. Se der instabilidade em algum jogo, desligue em Configurações → Tela → Gráficos."),
            Err(e) => fail("HAGS", &format!("precisa de administrador. {e}")),
        }
        "widgets_off" => {
            let a = reg_dword(
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "TaskbarDa",
                0,
            );
            let b = reg_dword(
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "ShowCopilotButton",
                0,
            );
            match (a, b) {
                (Ok(_), Ok(_)) => ok("Widgets/Copilot fora da barra de tarefas", "menos coisa rodando e chamando atenção. Reversível nas Configurações da barra de tarefas."),
                (Err(e), _) | (_, Err(e)) => fail("Widgets/Copilot", &e),
            }
        }
        "otimizacao_completa" => {
            let steps: Vec<String> = [
                "clean_temp",
                "flush_dns",
                "power_high",
                "game_mode_on",
                "transparency_off",
                "dvr_off",
                "mouse_accel_off",
            ]
            .iter()
            .map(|step| do_action(step))
            .collect();
            format!(
                "⚡ Otimização completa segura aplicada (tudo reversível, ponto de restauração já garantido na abertura):\n{}",
                steps.join("\n")
            )
        }
        "list_startup" => {
            let items = startup_items();
            if items.is_empty() {
                fail("Inicialização", "não consegui ler a lista de inicialização.")
            } else {
                let linhas: Vec<String> = items
                    .iter()
                    .take(40)
                    .map(|(name, location, _, enabled)| {
                        format!(
                            "[{}] {name} ({})",
                            if *enabled { "LIGADO" } else { "DESLIGADO" },
                            startup_source_label(location)
                        )
                    })
                    .collect();
                format!(
                    "Programas que abrem junto com o Windows ({} no total, sem duplicar):\n{}",
                    items.len(),
                    linhas.join("\n")
                )
            }
        }
        "top_processes" => match run_ps(
            "Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 12 @{n='Programa';e={$_.ProcessName}},@{n='RAM_MB';e={[math]::Round($_.WorkingSet64/1MB)}},@{n='CPU_s';e={[math]::Round($_.CPU)}} | Format-Table -AutoSize | Out-String -Width 160",
        ) {
            Ok(out) => format!("Quem mais consome memória agora:\n{out}"),
            Err(e) => fail("Processos", &e),
        }
        "system_info" => match run_ps(
            r#"
$gpu=Get-CimInstance Win32_VideoController | Sort-Object AdapterRAM -Descending | Select-Object -First 1
$ram=Get-CimInstance Win32_PhysicalMemory
$discos=Get-PhysicalDisk | ForEach-Object { "$($_.FriendlyName) · $($_.MediaType) · $([math]::Round($_.Size/1GB)) GB · saúde: $($_.HealthStatus)" }
$placa=Get-CimInstance Win32_BaseBoard
$bios=Get-CimInstance Win32_BIOS
@(
 "GPU: $($gpu.Name) · driver $($gpu.DriverVersion)",
 "RAM: $(@($ram).Count) pente(s) · $([math]::Round(($ram | Measure-Object Capacity -Sum).Sum/1GB)) GB · $(($ram | Select-Object -First 1).Speed) MHz",
 "Discos: $($discos -join ' | ')",
 "Placa-mãe: $($placa.Manufacturer) $($placa.Product) · BIOS $($bios.SMBIOSBIOSVersion)"
) -join "`n"
"#,
        ) {
            Ok(out) => format!("Info completa do PC:\n{out}"),
            Err(e) => fail("Info do PC", &e),
        }
        "disk_health" => match run_ps(
            "Get-PhysicalDisk | Select-Object FriendlyName,MediaType,HealthStatus,OperationalStatus,@{n='GB';e={[math]::Round($_.Size/1GB)}} | Format-Table -AutoSize | Out-String -Width 180",
        ) {
            Ok(out) => format!("Saúde dos discos (HealthStatus precisa estar Healthy):\n{out}"),
            Err(e) => fail("Saúde do disco", &e),
        }
        "dns_cloudflare" => match run_ps(
            "$a=Get-NetAdapter -Physical | Where-Object Status -eq 'Up' | Select-Object -First 1; if(-not $a){throw 'Nenhum adaptador de rede ativo encontrado.'}; Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ServerAddresses @('1.1.1.1','1.0.0.1') -ErrorAction Stop; Clear-DnsClientCache; \"DNS do adaptador $($a.Name) agora é Cloudflare (1.1.1.1).\"",
        ) {
            Ok(out) => ok("DNS trocado", &out),
            Err(e) => fail("DNS Cloudflare", &format!("precisa de administrador. {e}")),
        }
        "dns_auto" => match run_ps(
            "$a=Get-NetAdapter -Physical | Where-Object Status -eq 'Up' | Select-Object -First 1; if(-not $a){throw 'Nenhum adaptador de rede ativo encontrado.'}; Set-DnsClientServerAddress -InterfaceIndex $a.ifIndex -ResetServerAddresses -ErrorAction Stop; Clear-DnsClientCache; \"DNS do adaptador $($a.Name) voltou ao automático do provedor/roteador.\"",
        ) {
            Ok(out) => ok("DNS automático", &out),
            Err(e) => fail("DNS automático", &format!("precisa de administrador. {e}")),
        }
        "open_device_manager" => match spawn_tool("devmgmt.msc", &[]) {
            Ok(()) => ok("Gerenciador de Dispositivos aberto", "triângulo amarelo = driver com problema. Driver de GPU se atualiza pelo site da NVIDIA/AMD, não por programa milagroso."),
            Err(e) => fail("Dispositivos", &e),
        }
        "health_score" => match run_ps(
            r#"
$ErrorActionPreference='SilentlyContinue'
$os=Get-CimInstance Win32_OperatingSystem
$disk=Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$env:SystemDrive'"
$tempMB=[math]::Round(((Get-ChildItem $env:TEMP -Recurse -File -Force | Measure-Object Length -Sum).Sum)/1MB)
$startup=@(Get-CimInstance Win32_StartupCommand | Group-Object { $exe=$_.Command.Trim(); if($exe.StartsWith('"')){ $exe=($exe -split '"')[1] } elseif($exe -match '^(.+?\.exe)'){ $exe=$Matches[1] }; $exe=[Environment]::ExpandEnvironmentVariables($exe).ToLowerInvariant().Replace('/','\'); "$($_.Name.ToLowerInvariant())|$exe" }).Count
$up=[math]::Round(((Get-Date)-$os.LastBootUpTime).TotalHours,1)
$ramFreePct=[math]::Round($os.FreePhysicalMemory/$os.TotalVisibleMemorySize*100)
$diskFreePct=if($disk.Size){[math]::Round($disk.FreeSpace/$disk.Size*100)}else{100}
$game=(Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar').AutoGameModeEnabled
$dvr=(Get-ItemProperty 'HKCU:\System\GameConfigStore').GameDVR_Enabled
$mouse=(Get-ItemProperty 'HKCU:\Control Panel\Mouse').MouseSpeed
$score=100; $rec=@()
if($diskFreePct -lt 15){$score-=25; $rec+="Disco C: com só $diskFreePct% livre (-25) — limpe temporários/Lixeira e arquivos grandes."}
elseif($diskFreePct -lt 25){$score-=10; $rec+="Disco C: com $diskFreePct% livre (-10) — vale liberar espaço."}
if($tempMB -gt 1000){$score-=10; $rec+="$tempMB MB de temporários (-10) — limpe."}
elseif($tempMB -gt 500){$score-=5; $rec+="$tempMB MB de temporários (-5) — vale limpar."}
if($startup -gt 20){$score-=15; $rec+="$startup programas na inicialização (-15) — desative os desnecessários na aba Inicialização."}
elseif($startup -gt 10){$score-=8; $rec+="$startup programas na inicialização (-8) — revise a lista."}
if($up -gt 72){$score-=10; $rec+="PC ligado há $up h sem reiniciar (-10) — reinicie de verdade."}
if($ramFreePct -lt 15){$score-=10; $rec+="Só $ramFreePct% de RAM livre agora (-10) — veja Processos que mais pesam."}
if($game -eq 0){$score-=5; $rec+="Modo de Jogo desligado (-5) — ligue em Desempenho."}
if($dvr -eq 1){$score-=8; $rec+="Gravação em segundo plano ligada (-8) — desligue em Sistema e extras."}
if($mouse -ne '0'){$score-=5; $rec+="Aceleração do mouse ligada (-5) — desligue para mira 1:1."}
if($score -lt 0){$score=0}
if($rec.Count -eq 0){$rec=@('Nada urgente: o PC está bem cuidado. Rode a otimização completa antes da live e pronto.')}
"SCORE|$score"
$rec | ForEach-Object { "• $_" }
"#,
        ) {
            Ok(out) => out,
            Err(e) => fail("Saúde do PC", &e),
        },
        "net_diag" => net_action(NET_DIAG_PS),
        "net_optimize" => net_action(NET_OPTIMIZE_PS),
        "net_restore" => net_action(NET_RESTORE_PS),
        "net_driver" => net_action(NET_DRIVER_PS),
        "analyze_cleanup" => match run_ps(
            r#"
function Tam($path,$filtro='*'){ if(Test-Path $path){ [math]::Round(((Get-ChildItem $path -Recurse -File -Force -Filter $filtro -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1MB,1) } else { 0 } }
$lixeira=0
try{ $shell=New-Object -ComObject Shell.Application; $lixeira=[math]::Round((($shell.NameSpace(10).Items() | Measure-Object Size -Sum).Sum)/1MB,1) }catch{}
$temp=Tam $env:TEMP
$wu=Tam "$env:SystemRoot\SoftwareDistribution\Download"
$thumb=Tam "$env:LOCALAPPDATA\Microsoft\Windows\Explorer" 'thumbcache*.db'
$delivery=Tam "$env:SystemRoot\SoftwareDistribution\DeliveryOptimization"
$total=[math]::Round($temp+$lixeira+$wu+$thumb+$delivery,1)
@(
 "Temporários do usuário: $temp MB",
 "Lixeira: $lixeira MB",
 "Cache do Windows Update: $wu MB",
 "Cache de miniaturas: $thumb MB",
 "Delivery Optimization: $delivery MB",
 "TOTAL recuperável com segurança: $total MB"
) -join "`n"
"#,
        ) {
            Ok(out) => format!("Análise de limpeza (nada foi apagado ainda):\n{out}"),
            Err(e) => fail("Análise de limpeza", &e),
        },
        "clean_deep" => {
            let mut parts = vec![clean_temp()];
            match run_ps(
                r#"
$ErrorActionPreference='SilentlyContinue'
Clear-RecycleBin -Force
Remove-Item "$env:LOCALAPPDATA\Microsoft\Windows\Explorer\thumbcache*.db" -Force
Remove-Item "$env:SystemRoot\SoftwareDistribution\DeliveryOptimization\*" -Recurse -Force
Stop-Service wuauserv -Force
Remove-Item "$env:SystemRoot\SoftwareDistribution\Download\*" -Recurse -Force
Start-Service wuauserv
'ok'
"#,
            ) {
                Ok(_) => parts.push("✓ Limpeza profunda: Lixeira, miniaturas, Delivery Optimization e cache do Windows Update limpos (serviço do Update reiniciado).".into()),
                Err(e) => parts.push(format!("✗ Limpeza profunda parcial: {e} (cache do Windows Update exige administrador).")),
            }
            parts.join("\n")
        }
        "benchmark" => benchmark(),
        "export_report" => {
            let desktop = std::env::var("USERPROFILE")
                .map(|h| PathBuf::from(h).join("Desktop"))
                .unwrap_or_else(|_| PathBuf::from("."));
            let path = desktop.join("Relatorio-Otimizador-do-Covil.txt");
            let content = format!(
                "OTIMIZADOR DO COVIL — RELATÓRIO DO PC\n====================================\n\nDIAGNÓSTICO\n{}\n\nSAÚDE\n{}\n\n{}\n\nLIMPEZA\n{}\n",
                diagnostic(),
                do_action("health_score"),
                do_action("system_info"),
                do_action("analyze_cleanup"),
            );
            match std::fs::write(&path, content) {
                Ok(()) => ok("Relatório exportado", &format!("salvo em {}", path.display())),
                Err(e) => fail("Relatório", &format!("não consegui salvar em {}: {e}", path.display())),
            }
        }
        "debloat_list" => match run_ps(DEBLOAT_LIST_PS) {
            Ok(out) if !out.trim().is_empty() => {
                format!("Bloatware pré-instalado encontrado (removível pela Microsoft Store depois, se mudar de ideia):\n{out}")
            }
            Ok(_) => ok("Debloat", "nenhum bloatware da lista segura encontrado. PC limpo nesse ponto."),
            Err(e) => fail("Debloat", &e),
        },
        "debloat_remove" => match run_ps(DEBLOAT_REMOVE_PS) {
            Ok(out) => format!("Debloat aplicado:\n{out}"),
            Err(e) => fail("Debloat", &e),
        },
        "edge_remove" => match run_ps(EDGE_REMOVE_PS) {
            Ok(out) => format!("Remoção do Edge:\n{out}"),
            Err(e) => fail("Edge", &e),
        },
        "telemetry_off" => {
            let mut errors = Vec::new();
            let settings: &[(&str, &str, u32)] = &[
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_IrisRecommendations", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "ShowSyncProviderNotifications", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-338393Enabled", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-353694Enabled", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-353696Enabled", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SilentInstalledAppsEnabled", 0),
                (r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SystemPaneSuggestionsEnabled", 0),
            ];
            for (path, name, value) in settings {
                if let Err(e) = reg_dword(path, name, *value) {
                    errors.push(e);
                }
            }
            if errors.is_empty() {
                ok("Telemetria e sugestões desligadas", "ID de publicidade, experiências personalizadas, dicas, recomendações do menu Iniciar e instalação silenciosa de apps sugeridos. Não mexe no Defender nem em atualização de segurança.")
            } else {
                fail("Telemetria", &errors.join("; "))
            }
        }
        "drivers_check" => match run_ps(
            r#"
$ErrorActionPreference='SilentlyContinue'
$problemas=Get-CimInstance Win32_PnPEntity | Where-Object { $_.ConfigManagerErrorCode -ne 0 } | Select-Object Name,ConfigManagerErrorCode
$drivers=Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceClass -in 'DISPLAY','MEDIA','NET' -and $_.DriverDate } |
  Sort-Object DeviceClass,DeviceName |
  ForEach-Object {
    $velho = ((Get-Date)-$_.DriverDate).TotalDays -gt 730 -or $_.DriverProviderName -match 'Microsoft'
    $marca = if($velho){' ⚠ DESATUALIZADO'}else{''}
    "$($_.DeviceClass) · $($_.DeviceName) · driver $($_.DriverVersion) de $($_.DriverDate.ToString('dd/MM/yyyy'))$marca"
  }
$lines=@()
if($problemas){ $lines+='⚠ Dispositivos com problema:'; $problemas | ForEach-Object { $lines+="• $($_.Name) (código $($_.ConfigManagerErrorCode))" } }
else{ $lines+='✓ Nenhum dispositivo com erro no Gerenciador de Dispositivos.' }
$lines+='Drivers principais (vídeo/áudio/rede):'
$lines+=$drivers
$velhos=@(Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceClass -in 'DISPLAY','MEDIA','NET' -and $_.DriverDate -and (((Get-Date)-$_.DriverDate).TotalDays -gt 730 -or $_.DriverProviderName -match 'Microsoft') }).Count
if($velhos -gt 0){ $lines+="⚠ $velhos driver(s) principal(is) desatualizado(s). O de rede o Otimizador busca e instala sozinho (Sistema e extras > Driver de rede: buscar); GPU, pelo site da NVIDIA/AMD/Intel." }
else{ $lines+='✓ Drivers principais em dia.' }
$lines+='Programa que promete atualizar todos os drivers costuma instalar o errado; aqui só entra driver oficial conferido.'
$lines -join "`n"
"#,
        ) {
            Ok(out) => out,
            Err(e) => fail("Drivers", &e),
        },
        // winget sai com codigo diferente de zero quando algum pacote
        // falha ou nao ha atualizacao; a saida continua valendo, entao
        // captura tudo e resume em vez de tratar como erro seco.
        "winget_list" => match run_ps(
            r#"
$saida=& winget upgrade --accept-source-agreements 2>&1 | Out-String
function Extrair-Itens($saida){
  $linhas=$saida -split "`r?`n"
  $cab=$linhas | Where-Object { $_ -match '^(Nome|Name)\s' } | Select-Object -First 1
  $itens=@()
  if($cab){
    $iId=$cab.IndexOf('ID'); $iVer=[math]::Max($cab.IndexOf('Vers'),$cab.IndexOf('Version'))
    $iDisp=[math]::Max($cab.IndexOf('Dispon'),$cab.IndexOf('Available'))
    foreach($linha in $linhas){
      if($linha.Length -gt $iDisp -and $linha -notmatch '^(Nome|Name)\s' -and $linha -notmatch '^-+$' -and $linha -notmatch 'atualiza|upgrades? available'){
        $nome=$linha.Substring(0,$iId).Trim()
        $atual=$linha.Substring($iVer,$iDisp-$iVer).Trim()
        $resto=$linha.Substring($iDisp).Trim() -split '\s+'
        if($nome -and $resto.Count -ge 1){ $itens+="• ${nome}: $atual -> $($resto[0])" }
      }
    }
  }
  $itens
}
$itens=Extrair-Itens $saida
if($itens){ $itens -join "`n"; "Total: $($itens.Count) programa(s) com atualizacao disponivel." }
elseif($saida -match 'Nenhum|No available|No installed'){ 'Nenhum programa com atualizacao disponivel. Tudo em dia.' }
else{ $saida.Trim() }
"#,
        ) {
            Ok(out) => format!("Atualizações de aplicativos disponíveis (winget):\n{out}"),
            Err(e) => fail("Winget", &format!("não consegui listar (winget ausente?). {e}")),
        },
        "winget_upgrade_all" => match run_ps(
            r#"
function Rodar-WingetUsuario($argumentos){
  $admin=([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
  if(-not $admin){
    return (& winget $argumentos 2>&1 | Out-String)
  }
  $tmp=Join-Path $env:TEMP ('covil-winget-' + (Get-Date -Format 'HHmmssfff') + '.txt')
  $cmd="cmd /c winget $($argumentos -join ' ') > `"$tmp`" 2>&1"
  $p=Start-Process runas.exe -ArgumentList '/trustlevel:0x20000', $cmd -Wait -PassThru -WindowStyle Hidden
  if(Test-Path $tmp){ $saida=Get-Content $tmp -Raw; Remove-Item $tmp -Force; return $saida }
  return ''
}
# Pacote do usuario nao atualiza elevado e pacote da maquina pede
# administrador: duas passadas, cada uma no escopo certo.
$saidaUsuario=Rodar-WingetUsuario @('upgrade','--all','--silent','--accept-package-agreements','--accept-source-agreements','--scope','user')
$saidaMaquina=& winget upgrade --all --silent --accept-package-agreements --accept-source-agreements --scope machine 2>&1 | Out-String
$saida="$saidaUsuario`n$saidaMaquina"
$codigo=$LASTEXITCODE
$linhas=$saida -split "`r?`n" | Where-Object { $_ -match 'Successfully installed|instalado com|Failed|falha|error|erro' }
if($linhas){ $linhas -join "`n" }
function Extrair-Ids($saida){
  $linhas=$saida -split "`r?`n"
  $cab=$linhas | Where-Object { $_ -match '^(Nome|Name)\s' } | Select-Object -First 1
  $ids=@()
  if($cab){
    $iId=$cab.IndexOf('ID'); $iVer=[math]::Max($cab.IndexOf('Vers'),$cab.IndexOf('Version'))
    foreach($linha in $linhas){
      if($linha.Length -gt $iVer -and $linha -notmatch '^(Nome|Name)\s' -and $linha -notmatch '^-+$' -and $linha -notmatch 'atualiza|upgrades? available'){
        $id=$linha.Substring($iId,$iVer-$iId).Trim()
        if($id){ $ids+=$id }
      }
    }
  }
  $ids
}
# Quem nao aceitou modo silencioso (OBS, Epic, NanaZip...) ganha uma
# passada interativa, um por um: o instalador abre na tela e o
# usuario conclui clicando, em vez de ficar para tras sem explicacao.
$antes=& winget upgrade --accept-source-agreements 2>&1 | Out-String
foreach($id in (Extrair-Ids $antes)){
  "Atualizando $id com o instalador na tela (conclua clicando se ele pedir)..."
  $tentativa=& winget upgrade --id $id --accept-package-agreements --accept-source-agreements 2>&1 | Out-String
  if($tentativa -match 'escopo do usuario|user scope|privilegios de administrador|administrator privileges'){
    $tentativa=Rodar-WingetUsuario @('upgrade','--id',$id,'--accept-package-agreements','--accept-source-agreements')
  }
  ($tentativa -split "`r?`n" | Where-Object { $_ -match 'Successfully installed|instalado com|Failed|falha|error|erro' }) -join "`n"
}
$restantes=& winget upgrade --accept-source-agreements 2>&1 | Out-String
function Extrair-Itens($saida){
  $linhas=$saida -split "`r?`n"
  $cab=$linhas | Where-Object { $_ -match '^(Nome|Name)\s' } | Select-Object -First 1
  $itens=@()
  if($cab){
    $iId=$cab.IndexOf('ID'); $iVer=[math]::Max($cab.IndexOf('Vers'),$cab.IndexOf('Version'))
    $iDisp=[math]::Max($cab.IndexOf('Dispon'),$cab.IndexOf('Available'))
    foreach($linha in $linhas){
      if($linha.Length -gt $iDisp -and $linha -notmatch '^(Nome|Name)\s' -and $linha -notmatch '^-+$' -and $linha -notmatch 'atualiza|upgrades? available'){
        $nome=$linha.Substring(0,$iId).Trim()
        $atual=$linha.Substring($iVer,$iDisp-$iVer).Trim()
        $resto=$linha.Substring($iDisp).Trim() -split '\s+'
        if($nome -and $resto.Count -ge 1){ $itens+="• ${nome}: $atual -> $($resto[0])" }
      }
    }
  }
  $itens
}
$nomes=Extrair-Itens $restantes
if($nomes){
  "Restaram $($nomes.Count) programa(s) sem atualizar:"
  $nomes -join "`n"
  'Esses resistiram ate ao instalador na tela. Feche o programa por completo (inclusive na bandeja, perto do relogio) e clique de novo, ou atualize pelo proprio aplicativo.'
} elseif($restantes -match 'Nenhum|No available|No installed'){
  'Todos os aplicativos atualizados. Nada restou.'
} else {
  "winget terminou (codigo $codigo). Confira em Atualizacoes de apps o que restou."
}
"#,
        ) {
            Ok(out) => format!("Atualização de aplicativos (winget):\n{out}"),
            Err(e) => fail("Winget", &e),
        },
        "windows_update_scan" => {
            let _ = spawn_tool("UsoClient.exe", &["StartScan"]);
            match open_target("ms-settings:windowsupdate") {
                Ok(()) => ok("Windows Update", "busca de atualizações iniciada e tela aberta. Instale o que aparecer e reinicie se pedir."),
                Err(e) => fail("Windows Update", &e),
            }
        }
        "windows_update_pause" => match run_ps(
            r#"
$ErrorActionPreference='Stop'
$chave='HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings'
$agora=(Get-Date).ToUniversalTime()
$expira=(Get-ItemProperty $chave -Name PauseUpdatesExpiryTime -ErrorAction SilentlyContinue).PauseUpdatesExpiryTime
$pausado=$false
if($expira){ try{ $pausado=[datetime]::Parse($expira).ToUniversalTime() -gt $agora }catch{} }
if($pausado){
  foreach($nome in 'PauseFeatureUpdatesStartTime','PauseQualityUpdatesStartTime','PauseUpdatesStartTime','PauseFeatureUpdatesEndTime','PauseQualityUpdatesEndTime','PauseUpdatesExpiryTime'){
    Remove-ItemProperty $chave -Name $nome -ErrorAction SilentlyContinue
  }
  'Windows Update retomado: as atualizacoes voltam a baixar e instalar normalmente. Use Buscar Windows Update para conferir o que ficou pendente.'
} else {
  $inicio=$agora.ToString('yyyy-MM-ddTHH:mm:ssZ')
  $fim=$agora.AddDays(35).ToString('yyyy-MM-ddTHH:mm:ssZ')
  New-ItemProperty $chave -Name FlightSettingsMaxPauseDays -Value 35 -PropertyType DWord -Force | Out-Null
  foreach($nome in 'PauseFeatureUpdatesStartTime','PauseQualityUpdatesStartTime','PauseUpdatesStartTime'){
    New-ItemProperty $chave -Name $nome -Value $inicio -PropertyType String -Force | Out-Null
  }
  foreach($nome in 'PauseFeatureUpdatesEndTime','PauseQualityUpdatesEndTime','PauseUpdatesExpiryTime'){
    New-ItemProperty $chave -Name $nome -Value $fim -PropertyType String -Force | Out-Null
  }
  "Windows Update pausado por 35 dias (ate $($agora.AddDays(35).ToLocalTime().ToString('dd/MM/yyyy'))). Nada baixa nem instala nesse periodo - nem correcao de seguranca. Para retomar antes, clique neste mesmo botao."
}
"#,
        ) {
            Ok(out) => out,
            Err(e) => fail("Windows Update", &format!("precisa de administrador. {e}")),
        },
        "temperatures" => match run_ps(TEMPERATURES_PS) {
            Ok(out) => out,
            Err(e) => fail("Temperaturas", &e),
        }
        _ => fail("Ação desconhecida", "esta ação não existe nesta versão."),
    }
}

/// O processo atual está elevado (administrador)?
#[cfg(windows)]
fn is_admin() -> bool {
    use std::ffi::c_void;
    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
        fn GetTokenInformation(
            token: *mut c_void, class: u32, info: *mut c_void, len: u32, ret_len: *mut u32,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    unsafe {
        let mut token: *mut c_void = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), 0x0008, &mut token) == 0 {
            return false;
        }
        // TOKEN_ELEVATION { DWORD TokenIsElevated } — classe 20
        let mut elevated: u32 = 0;
        let mut ret: u32 = 0;
        let ok = GetTokenInformation(
            token,
            20,
            &mut elevated as *mut u32 as *mut c_void,
            4,
            &mut ret,
        );
        CloseHandle(token);
        ok != 0 && elevated != 0
    }
}
#[cfg(not(windows))]
fn is_admin() -> bool {
    false
}

fn protection_cache_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(base)
        .join("OtimizadorDoCovil")
        .join("ultima-protecao.txt")
}

/// Registra que um ponto foi criado/verificado agora. Evita pedir
/// administrador a cada abertura: nas próximas 24h o app sabe que está
/// protegido (é o mesmo intervalo em que o Windows não cria outro ponto).
fn mark_protected_cache() {
    let path = protection_cache_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let _ = std::fs::write(path, now.to_string());
}

fn protection_cache_age_hours() -> Option<f64> {
    let text = std::fs::read_to_string(protection_cache_path()).ok()?;
    let saved: u64 = text.trim().parse().ok()?;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if now >= saved {
        Some((now - saved) as f64 / 3600.0)
    } else {
        None
    }
}

/// Proteção automática da abertura: garante um ponto de restauração recente
/// ANTES de liberar os botões, para o usuário não clicar em tudo sem proteção.
///
/// Devolve (status, mensagem):
/// - "OK": protegido (ponto criado agora, recente, ou verificado há <24h).
/// - "ELEVATE": sem ponto recente e sem administrador — a interface pede
///   elevação automaticamente (UAC) e reabre elevado para criar o ponto.
///   É isso que faz o ponto ser criado de verdade, sem depender de clique.
/// - "FAIL": nem elevado conseguiu (ex.: Proteção do Sistema bloqueada).
fn auto_restore_point() -> (&'static str, String) {
    if !cfg!(windows) {
        return ("FAIL", "Proteção automática só funciona no Windows.".into());
    }
    if let Some(age) = protection_cache_age_hours() {
        if age < 24.0 {
            return (
                "OK",
                format!(
                    "🛡 Proteção ativa: ponto de restauração criado/verificado há {age:.1} h (vale por 24 h). Botões liberados."
                ),
            );
        }
    }
    let script = r#"
try {
  $ultimo = $null
  try { $ultimo = Get-ComputerRestorePoint -ErrorAction Stop | Sort-Object CreationTime -Descending | Select-Object -First 1 } catch {}
  if ($ultimo) {
    $quando = [System.Management.ManagementDateTimeConverter]::ToDateTime($ultimo.CreationTime)
    if (((Get-Date) - $quando).TotalHours -lt 24) {
      Write-Output ("RECENTE|" + $quando.ToString('dd/MM/yyyy HH:mm'))
      exit 0
    }
  }
  try { Enable-ComputerRestore -Drive $env:SystemDrive -ErrorAction Stop } catch {}
  Checkpoint-Computer -Description 'Otimizador do Covil - protecao automatica' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop
  Write-Output 'CRIADO|'
} catch {
  Write-Output ('ERRO|' + $_.Exception.Message)
}
"#;
    match run_ps(script) {
        Ok(out) => {
            let out = out.trim();
            if let Some(quando) = out.strip_prefix("RECENTE|") {
                mark_protected_cache();
                (
                    "OK",
                    format!("🛡 Proteção ativa: já existe ponto de restauração recente ({quando}). Botões liberados."),
                )
            } else if out.starts_with("CRIADO|") {
                mark_protected_cache();
                (
                    "OK",
                    "🛡 Proteção ativa: ponto de restauração criado agora, antes de qualquer clique. Botões liberados.".into(),
                )
            } else {
                let detalhe = out.strip_prefix("ERRO|").unwrap_or(out).to_string();
                if is_admin() {
                    (
                        "FAIL",
                        format!(
                            "⚠ SEM ponto de restauração, mesmo como administrador ({detalhe}). Provavelmente a Proteção do Sistema está desligada/bloqueada neste PC. Ative em: Painel de Controle → Sistema → Proteção do Sistema → disco C: → Configurar → Ativar."
                        ),
                    )
                } else {
                    (
                        "ELEVATE",
                        format!(
                            "🛡 Para criar o ponto de restauração automaticamente, o Windows exige administrador ({detalhe}). Pedindo elevação agora — aprove o pedido do Windows."
                        ),
                    )
                }
            }
        }
        Err(e) => {
            if is_admin() {
                ("FAIL", format!("⚠ SEM ponto de restauração: falha ao criar ({e})."))
            } else {
                (
                    "ELEVATE",
                    "🛡 Pedindo administrador automaticamente para criar o ponto de restauração — aprove o pedido do Windows.".into(),
                )
            }
        }
    }
}

/// Ações que alteram o sistema (exigem proteção ou confirmação extra).
fn is_modifying(id: &str) -> bool {
    matches!(
        id,
        "clean_temp"
            | "empty_recycle"
            | "power_high"
            | "power_balanced"
            | "game_mode_on"
            | "transparency_off"
            | "transparency_on"
            | "visual_performance"
            | "visual_default"
            | "modo_live"
            | "reverter_live"
            | "dvr_off"
            | "mouse_accel_off"
            | "hags_on"
            | "widgets_off"
            | "otimizacao_completa"
            | "dns_cloudflare"
            | "dns_auto"
            | "net_optimize"
            | "net_restore"
            | "net_driver"
            | "clean_deep"
            | "debloat_remove"
            | "edge_remove"
            | "telemetry_off"
            | "winget_upgrade_all"
    )
}

/// Benchmark rápido e honesto: CPU, memória e disco, para comparar
/// antes/depois sem depender de promessa. Não é teste de FPS.
fn benchmark() -> String {
    use std::time::Instant;
    // CPU: mistura aritmética em 1 núcleo por ~1s de trabalho fixo
    let start = Instant::now();
    let mut acc: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in 0..300_000_000u64 {
        acc = acc.wrapping_mul(6364136223846793005).wrapping_add(i ^ (acc >> 33));
    }
    let cpu_s = start.elapsed().as_secs_f64();
    std::hint::black_box(acc);
    // Memória: cópia de 512 MB
    let src = vec![7u8; 512 * 1024 * 1024];
    let mut dst = vec![0u8; 512 * 1024 * 1024];
    let start = Instant::now();
    dst.copy_from_slice(&src);
    let mem_s = start.elapsed().as_secs_f64();
    std::hint::black_box(&dst);
    // Disco: escrever e reler 128 MB em temporários
    let path = std::env::temp_dir().join("otimizador-covil-benchmark.tmp");
    let data = vec![0xA5u8; 128 * 1024 * 1024];
    let start = Instant::now();
    let write_ok = std::fs::write(&path, &data).is_ok();
    let write_s = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let read_ok = std::fs::read(&path).map(|d| d.len()).unwrap_or(0) == data.len();
    let read_s = start.elapsed().as_secs_f64();
    let _ = std::fs::remove_file(&path);
    format!(
        "🏁 Benchmark rápido (compare antes/depois das otimizações):\n• CPU (1 núcleo): {:.2} s no teste fixo\n• Memória: {:.0} MB/s de cópia\n• Disco: escrita {:.0} MB/s · leitura {:.0} MB/s{}\nIsso mede o PC, não FPS de jogo — FPS depende do jogo e da GPU.",
        cpu_s,
        512.0 / mem_s.max(0.001),
        if write_ok { 128.0 / write_s.max(0.001) } else { 0.0 },
        if read_ok { 128.0 / read_s.max(0.001) } else { 0.0 },
        if write_ok && read_ok { "" } else { " (falha no teste de disco)" }
    )
}

/// Itens de inicialização com estado: (nome, local, comando, ligado).
fn startup_items() -> Vec<(String, String, String, bool)> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
function Estado($hive,$nome){
  # HKU nao e unidade padrao do PowerShell: usa o provedor Registry::
  $caminho=if($hive -like 'HKU:*'){ "Registry::HKEY_USERS\$($hive.Substring(5))\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" }
           else { "$hive\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" }
  $v=(Get-ItemProperty $caminho -Name $nome).$nome
  if($v -and $v[0] -eq 3){ '0' } else { '1' }
}
Get-CimInstance Win32_StartupCommand | ForEach-Object {
  $hive=if($_.Location -like 'HKLM*'){'HKLM:'}elseif($_.Location -like 'HKCU*'){'HKCU:'}elseif($_.Location -match '^HKU\\(S-[0-9-]+)'){"HKU:\$($Matches[1])"}else{''}
  $estado=if($hive){ Estado $hive $_.Name } else { '1' }
  "$($_.Name)|$($_.Location)|$estado|$($_.Command)"
}
"#;
    let items = match run_ps(script) {
        Ok(out) => out
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(4, '|');
                let name = parts.next()?.trim().to_string();
                let location = parts.next()?.trim().to_string();
                let enabled = parts.next()?.trim() != "0";
                let command = parts.next().unwrap_or("").trim().to_string();
                if name.is_empty() {
                    None
                } else {
                    Some((name, location, command, enabled))
                }
            })
            .collect::<Vec<_>>(),
        Err(_) => Vec::new(),
    };
    dedupe_startup_items(items)
}

/// Extrai e normaliza o executável de um comando de inicialização:
/// sem aspas, sem argumentos, variáveis de ambiente expandidas,
/// minúsculas e barras uniformes. É a chave da deduplicação.
fn normalize_startup_exe(command: &str) -> String {
    let cmd = command.trim();
    let exe = if let Some(rest) = cmd.strip_prefix('"') {
        rest.split('"').next().unwrap_or(rest).to_string()
    } else {
        let lower = cmd.to_lowercase();
        match lower.find(".exe") {
            Some(pos) => cmd[..pos + 4].to_string(),
            None => cmd.split_whitespace().next().unwrap_or("").to_string(),
        }
    };
    // Expande %VARIAVEL% com o ambiente do processo (no Windows real
    // resolve %ProgramFiles%, %LOCALAPPDATA% etc.).
    let mut expanded = String::new();
    let mut rest = exe.as_str();
    while let Some(start) = rest.find('%') {
        expanded.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let var = &after[..end];
                match std::env::var(var) {
                    Ok(value) => expanded.push_str(&value),
                    Err(_) => {
                        expanded.push('%');
                        expanded.push_str(var);
                        expanded.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                expanded.push_str(&rest[start..]);
                rest = "";
                break;
            }
        }
    }
    expanded.push_str(rest);
    expanded.trim().replace('/', "\\").to_lowercase()
}

/// Rótulo curto e discreto da fonte de uma entrada de inicialização.
/// Aceita vários locais separados por quebra de linha (item deduplicado).
fn startup_source_label(location: &str) -> String {
    let mut labels: Vec<&str> = Vec::new();
    for loc in location.lines() {
        let upper = loc.to_uppercase();
        let label = if upper.contains("WOW6432NODE") {
            "HKLM 32 bits"
        } else if upper.starts_with("HKLM") {
            "HKLM"
        } else if upper.starts_with("HKCU") {
            "HKCU"
        } else if upper.starts_with("HKU") {
            "HKU"
        } else {
            "pasta Inicializar"
        };
        if !labels.contains(&label) {
            labels.push(label);
        }
    }
    labels.join("+")
}

/// O Win32_StartupCommand devolve o mesmo programa uma vez por fonte
/// (HKCU Run, HKLM Run, HKLM WOW6432Node, pasta Inicializar...), e a
/// lista mostrava AMDNoiseSuppression três vezes. O Gerenciador de
/// Tarefas mostra uma linha por programa; aqui agrupamos por
/// nome + executável normalizado, guardando todos os locais (um por
/// linha) para o liga/desliga alcançar todas as fontes. Estado: se
/// qualquer fonte estiver ligada (StartupApproved), o programa abre
/// junto com o Windows, então a linha fica LIGADO.
fn dedupe_startup_items(
    items: Vec<(String, String, String, bool)>,
) -> Vec<(String, String, String, bool)> {
    let mut merged: Vec<(String, String, String, bool)> = Vec::new();
    let mut keys: Vec<(String, String)> = Vec::new();
    for (name, location, command, enabled) in items {
        let exe = normalize_startup_exe(&command);
        let key = (
            name.trim().to_lowercase(),
            if exe.is_empty() {
                command.trim().to_lowercase()
            } else {
                exe
            },
        );
        match keys.iter().position(|k| *k == key) {
            Some(idx) => {
                let existing = &mut merged[idx];
                if !existing.1.lines().any(|l| l == location) {
                    existing.1.push('\n');
                    existing.1.push_str(&location);
                }
                existing.3 = existing.3 || enabled;
            }
            None => {
                keys.push(key);
                merged.push((name, location, command, enabled));
            }
        }
    }
    merged
}

/// Liga/desliga um item de inicialização do jeito oficial do Windows
/// (StartupApproved), sem apagar o registro do programa.
/// Liga/desliga em todas as fontes do item (depois da deduplicação um
/// programa pode ter entrada em HKCU, HKLM e pasta Inicializar ao mesmo
/// tempo). Sem isso, desligar uma fonte só deixaria o programa abrindo
/// pela outra, diferente do Gerenciador de Tarefas.
fn toggle_startup(name: &str, location: &str, enable: bool) -> String {
    let locais: Vec<&str> = location.lines().filter(|l| !l.trim().is_empty()).collect();
    if locais.len() <= 1 {
        return toggle_startup_one(name, location, enable);
    }
    let mut mensagens: Vec<String> = Vec::new();
    for local in locais {
        let msg = toggle_startup_one(name, local, enable);
        if !mensagens.contains(&msg) {
            mensagens.push(msg);
        }
    }
    mensagens.join("\n")
}

fn toggle_startup_one(name: &str, location: &str, enable: bool) -> String {
    let hive_owned;
    let hive = if location.starts_with("HKLM") {
        "HKLM"
    } else if location.starts_with("HKCU") {
        "HKCU"
    } else if location.starts_with("HKU\\") {
        // Ex.: HKU\S-1-5-19\SOFTWARE\...\Run (contas de servico do
        // Windows, onde o OneDriveSetup se esconde). O StartupApproved
        // fica na mesma hive do item.
        let sid = location[4..].split('\\').next().unwrap_or("");
        hive_owned = format!("HKU\\{sid}");
        &hive_owned
    } else {
        // Item da pasta Inicializar (atalho .lnk): desligar = mover o
        // atalho para a pasta de reserva do Otimizador, sem apagar.
        // Restaurar é mover de volta para shell:startup.
        if enable {
            return format!(
                "✗ “{name}” foi desligado movendo o atalho. Para religar, mova o arquivo de volta de %LOCALAPPDATA%\\OtimizadorDoCovil\\inicializar-desligados para a pasta Inicializar (Win+R → shell:startup)."
            );
        }
        let mut pastas: Vec<std::path::PathBuf> = Vec::new();
        if let Ok(appdata) = std::env::var("APPDATA") {
            pastas.push(
                std::path::PathBuf::from(appdata)
                    .join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
            );
        }
        if let Ok(program_data) = std::env::var("ProgramData") {
            pastas.push(
                std::path::PathBuf::from(program_data)
                    .join(r"Microsoft\Windows\Start Menu\Programs\StartUp"),
            );
        }
        let reserva = std::env::var("LOCALAPPDATA")
            .map(|d| {
                std::path::PathBuf::from(d)
                    .join(r"OtimizadorDoCovil\inicializar-desligados")
            })
            .unwrap_or_else(|_| std::path::PathBuf::from(r"C:\OtimizadorDoCovil\inicializar-desligados"));
        let _ = std::fs::create_dir_all(&reserva);
        let mut movidos = 0;
        for pasta in &pastas {
            if let Ok(entradas) = std::fs::read_dir(pasta) {
                for entrada in entradas.flatten() {
                    let arquivo = entrada.path();
                    let nome_arquivo = arquivo
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let sem_ext = nome_arquivo
                        .rsplit_once('.')
                        .map(|(base, _)| base.to_string())
                        .unwrap_or_else(|| nome_arquivo.clone());
                    if nome_arquivo.eq_ignore_ascii_case(name)
                        || sem_ext.eq_ignore_ascii_case(name)
                    {
                        let destino = reserva.join(&nome_arquivo);
                        if std::fs::rename(&arquivo, &destino).is_ok()
                            || (std::fs::copy(&arquivo, &destino).is_ok()
                                && std::fs::remove_file(&arquivo).is_ok())
                        {
                            movidos += 1;
                        }
                    }
                }
            }
        }
        return if movidos > 0 {
            format!(
                "✓ “{name}” desligado: atalho movido para {} (nada apagado; para religar, mova de volta para shell:startup). Vale no próximo login.",
                reserva.display()
            )
        } else {
            format!(
                "✗ Não achei o atalho de “{name}” nas pastas Inicializar. Confira em Win+R → shell:startup."
            )
        };
    };
    let path = format!(
        r"{hive}\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
    );
    let data = if enable {
        "020000000000000000000000"
    } else {
        "030000000000000000000000"
    };
    match run_cmd(
        "reg",
        &["add", &path, "/v", name, "/t", "REG_BINARY", "/d", data, "/f"],
    ) {
        Ok(_) => format!(
            "✓ “{name}” {} na inicialização. Vale no próximo login/reinício.",
            if enable { "ligado" } else { "desligado" }
        ),
        Err(e) => format!("✗ Não consegui alterar “{name}” (item de HKLM exige administrador): {e}"),
    }
}


// ---------------------------------------------------------------------------
// Desinstalador sem resíduo
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct InstalledProgram {
    name: String,
    version: String,
    publisher: String,
    /// 0 = o Windows não informou (EstimatedSize vazio, comum em jogo da
    /// Steam/Epic). Nunca mostrar como "0 MB".
    size_mb: f64,
    /// Tamanho que o instalador declarou no registro (EstimatedSize).
    /// Costuma ser chute: 1 MB para ferramenta com pasta bem maior,
    /// ou valor velho que nunca atualiza. Guardado só para comparar.
    declared_size_mb: f64,
    /// Tamanho veio de medição da pasta, não do registro.
    size_from_folder: bool,
    /// Já tentou medir (ou veio do cache): não medir de novo à toa.
    size_checked: bool,
    install_location: String,
    /// Pasta para medir o tamanho quando InstallLocation vem vazio
    /// (derivada do ícone/desinstalador). Só para medir, nunca para apagar.
    size_location: String,
    uninstall_string: String,
    quiet_uninstall_string: String,
    registry_key: String,
}

/// Cache dos tamanhos medidos na pasta, para a lista já abrir completa nas
/// próximas vezes sem medir 84 pastas de novo. Vale 7 dias.
fn measured_sizes_cache() -> Vec<(String, String, f64, u64)> {
    let Ok(base) = std::env::var("LOCALAPPDATA") else {
        return Vec::new();
    };
    let file = PathBuf::from(base)
        .join("OtimizadorDoCovil")
        .join("tamanhos-medidos.txt");
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    std::fs::read_to_string(file)
        .map(|text| {
            text.lines()
                .filter_map(|line| {
                    let f: Vec<&str> = line.split('\t').collect();
                    if f.len() != 4 {
                        return None;
                    }
                    let mb: f64 = f[2].parse().ok()?;
                    let when: u64 = f[3].parse().ok()?;
                    if now.saturating_sub(when) > 7 * 24 * 3600 {
                        return None;
                    }
                    Some((f[0].to_string(), f[1].to_string(), mb, when))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_measured_size(name: &str, location: &str, mb: Option<f64>) {
    let Ok(base) = std::env::var("LOCALAPPDATA") else {
        return;
    };
    let dir = PathBuf::from(base).join("OtimizadorDoCovil");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("tamanhos-medidos.txt");
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut lines: Vec<String> = std::fs::read_to_string(&file)
        .map(|text| {
            text.lines()
                .filter(|line| {
                    let f: Vec<&str> = line.split('\t').collect();
                    !(f.len() == 4 && f[0] == name && f[1] == location)
                })
                .map(|l| l.to_string())
                .collect()
        })
        .unwrap_or_default();
    // -1 = tentou medir e não deu (pasta gigante/inexistente): não repetir
    // a medição a cada abertura.
    lines.push(format!(
        "{name}\t{location}\t{}\t{now}",
        mb.unwrap_or(-1.0)
    ));
    let _ = std::fs::write(&file, lines.join("\n"));
}

/// Pasta provável do programa para medir tamanho, quando o registro não
/// traz InstallLocation: pasta do ícone de exibição ou do desinstalador.
fn derive_size_location(
    name: &str,
    install_location: &str,
    display_icon: &str,
    uninstall_string: &str,
) -> String {
    if !install_location.trim().is_empty() {
        return install_location.trim().to_string();
    }
    let icon = display_icon
        .trim()
        .trim_matches('"')
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches('"');
    if icon.contains(":\\") {
        // Ícone de jogo Steam mora em Steam\\steam\\games: medir aquilo
        // dá o tamanho da pasta de ícones (Delta Force "5 MB"), não do jogo.
        let icon_lower = icon.to_lowercase();
        if !icon_lower.contains("\\steam\\steam\\")
            && !icon_lower.ends_with("\\steam.exe")
        {
            if let Some(parent) = PathBuf::from(icon).parent() {
                return parent.to_string_lossy().into();
            }
        }
    }
    if let Some((exe, _)) = split_uninstall_command(uninstall_string) {
        let exe_lower = exe.to_lowercase();
        // Steam/msiexec são lançadores compartilhados: a pasta deles não é
        // a pasta do jogo/programa.
        if exe.contains(":\\")
            && !exe_lower.ends_with("steam.exe")
            && !exe_lower.contains("msiexec")
        {
            if let Some(parent) = PathBuf::from(&exe).parent() {
                return parent.to_string_lossy().into();
            }
        }
    }
    // Último recurso: pasta com o nome exato do programa nos lugares
    // padrão de instalação. Caso real: Microsoft Update Health Tools
    // não registra pasta nem ícone útil, mas vive em
    // C:\Program Files\Microsoft Update Health Tools. Só aceita se a
    // pasta existir de verdade; é só para medir, nunca para apagar.
    let clean_name = name.trim();
    if !clean_name.is_empty()
        && !clean_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
    {
        let mut bases: Vec<PathBuf> = steam_library_roots()
            .into_iter()
            .map(|root| root.join("steamapps").join("common"))
            .collect();
        bases.extend([
            std::env::var_os("ProgramFiles").map(PathBuf::from),
            std::env::var_os("ProgramFiles(x86)").map(PathBuf::from),
            std::env::var_os("LOCALAPPDATA")
                .map(|v| PathBuf::from(v).join("Programs")),
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
            std::env::var_os("ProgramData").map(PathBuf::from),
            std::env::var_os("APPDATA").map(PathBuf::from),
        ]
        .into_iter()
        .flatten());
        for base in bases {
            let candidate = base.join(clean_name);
            if candidate.is_dir() {
                return candidate.to_string_lossy().into();
            }
        }
    }
    String::new()
}

/// Resíduo encontrado: (tipo, descrição, alvo)
/// tipo: "pasta" | "arquivo" | "registro" | "atalho" | "inicializacao" | "orfa"
type Residue = (String, String, String);

fn installed_programs() -> Vec<InstalledProgram> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$caminhos=@(
 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$vistos=@{}
Get-ItemProperty $caminhos | Where-Object { $_.DisplayName -and $_.SystemComponent -ne 1 -and $_.UninstallString } |
  Sort-Object DisplayName | ForEach-Object {
    $chave="$($_.DisplayName)|$($_.DisplayVersion)"
    if(-not $vistos.ContainsKey($chave)){
      $vistos[$chave]=$true
      $reg=$_.PSPath -replace '^Microsoft\.PowerShell\.Core\\Registry::',''
      $tam=if($_.EstimatedSize){[math]::Round($_.EstimatedSize/1024,1)}else{0}
      @($_.DisplayName,$_.DisplayVersion,$_.Publisher,$tam,$_.InstallLocation,$_.UninstallString,$_.QuietUninstallString,$reg,$_.DisplayIcon) -join "`t"
    }
  }
"#;
    let cache = measured_sizes_cache();
    match run_ps(script) {
        Ok(out) => out
            .lines()
            .filter_map(|line| {
                let f: Vec<&str> = line.split('\t').collect();
                if f.len() < 8 || f[0].trim().is_empty() {
                    return None;
                }
                let name: String = f[0].trim().into();
                let install_location: String = f[4].trim().into();
                let uninstall_string: String = f[5].trim().into();
                let display_icon = if f.len() > 8 { f[8].trim() } else { "" };
                let size_location =
                    derive_size_location(&name, &install_location, display_icon, &uninstall_string);
                let declared_size_mb: f64 =
                    f[3].trim().replace(',', ".").parse().unwrap_or(0.0);
                let mut size_mb = declared_size_mb;
                let mut size_from_folder = false;
                let mut size_checked = false;
                if let Some((_, _, cached_mb, _)) = cache
                    .iter()
                    .find(|(n, loc, _, _)| n == &name && loc == &size_location)
                {
                    size_checked = true;
                    if *cached_mb > 0.0 {
                        size_mb = *cached_mb;
                        size_from_folder = true;
                    }
                }
                Some(InstalledProgram {
                    name,
                    version: f[1].trim().into(),
                    publisher: f[2].trim().into(),
                    size_mb,
                    declared_size_mb,
                    size_from_folder,
                    size_checked,
                    install_location,
                    size_location,
                    uninstall_string,
                    quiet_uninstall_string: f[6].trim().into(),
                    registry_key: f[7].trim().into(),
                })
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn name_tokens(name: &str, publisher: &str) -> Vec<String> {
    let stop = [
        "microsoft", "windows", "version", "x64", "x86", "64bit", "32bit", "the", "for",
        "setup", "install", "update", "updater", "launcher", "edition", "software",
    ];
    let mut tokens: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric())
        .map(|t| t.to_lowercase())
        .filter(|t| t.len() >= 4 && !stop.contains(&t.as_str()))
        .collect();
    let pub_norm = normalize(publisher);
    if pub_norm.len() >= 4 && !stop.contains(&pub_norm.as_str()) {
        tokens.push(pub_norm);
    }
    tokens.sort();
    tokens.dedup();
    tokens
}

fn folder_size_mb(path: &PathBuf) -> f64 {
    fn walk(dir: &PathBuf, total: &mut u64) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                if let Ok(meta) = entry.metadata() {
                    if meta.is_dir() {
                        walk(&entry.path(), total);
                    } else {
                        *total += meta.len();
                    }
                }
            }
        }
    }
    let mut total = 0u64;
    walk(path, &mut total);
    total as f64 / 1024.0 / 1024.0
}

/// Tamanho da pasta com teto de entradas: devolve None se estourar o teto
/// (pasta gigante de jogo) em vez de travar a interface medindo.
fn folder_size_mb_capped(path: &PathBuf, max_entries: usize) -> Option<f64> {
    fn walk(dir: &PathBuf, total: &mut u64, count: &mut usize, max: usize) -> bool {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                *count += 1;
                if *count > max {
                    return false;
                }
                if let Ok(meta) = entry.metadata() {
                    if meta.is_dir() {
                        if !walk(&entry.path(), total, count, max) {
                            return false;
                        }
                    } else {
                        *total += meta.len();
                    }
                }
            }
        }
        true
    }
    let mut total = 0u64;
    let mut count = 0usize;
    if walk(path, &mut total, &mut count, max_entries) {
        Some(total as f64 / 1024.0 / 1024.0)
    } else {
        None
    }
}

/// Arquivo alterado mais recentemente dentro da pasta (recursivo, com teto).
/// A data da pasta de topo NÃO serve como "último uso": no NTFS ela não muda
/// quando o programa mexe em arquivos nas subpastas.
fn folder_newest_activity(path: &PathBuf) -> Option<SystemTime> {
    fn walk(dir: &PathBuf, newest: &mut Option<SystemTime>, count: &mut usize, depth: usize) {
        if depth > 6 || *count > 20000 {
            return;
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                *count += 1;
                if *count > 20000 {
                    return;
                }
                if let Ok(meta) = entry.metadata() {
                    if let Ok(modified) = meta.modified() {
                        if newest.map(|n| modified > n).unwrap_or(true) {
                            *newest = Some(modified);
                        }
                    }
                    if meta.is_dir() {
                        walk(&entry.path(), newest, count, depth + 1);
                    }
                }
            }
        }
    }
    let mut newest = None;
    let mut count = 0usize;
    walk(path, &mut newest, &mut count, 0);
    newest
}

fn format_size_mb(mb: f64) -> String {
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0).replace('.', ",")
    } else if mb >= 1.0 {
        format!("{mb:.0} MB")
    } else {
        format!("{:.1} MB", mb).replace('.', ",")
    }
}

/// Pastas que o usuário mandou ignorar na varredura de órfãs (falso positivo
/// confirmado por ele não volta a cada escaneamento).
fn ignored_residue_paths() -> Vec<String> {
    let Ok(base) = std::env::var("LOCALAPPDATA") else {
        return Vec::new();
    };
    let file = PathBuf::from(base)
        .join("OtimizadorDoCovil")
        .join("residuos-ignorados.txt");
    std::fs::read_to_string(file)
        .map(|text| {
            text.lines()
                .map(|l| l.trim().to_lowercase())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn ignore_residue_path(path: &str) -> String {
    let Ok(base) = std::env::var("LOCALAPPDATA") else {
        return "Não consegui localizar a pasta de dados do app para guardar o ignorado.".into();
    };
    let dir = PathBuf::from(base).join("OtimizadorDoCovil");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("residuos-ignorados.txt");
    let mut current = std::fs::read_to_string(&file).unwrap_or_default();
    if !current
        .lines()
        .any(|l| l.trim().eq_ignore_ascii_case(path))
    {
        if !current.is_empty() && !current.ends_with('\n') {
            current.push('\n');
        }
        current.push_str(path);
        current.push('\n');
        if std::fs::write(&file, current).is_err() {
            return format!("Não consegui guardar {path} na lista de ignorados.");
        }
    }
    format!("Ignorado daqui pra frente: {path} não aparece mais como pasta órfã.")
}

/// Tudo que prova que um programa existe neste PC, para a varredura de órfãs
/// não acusar pasta de programa vivo: registro de desinstalação INTEIRO (sem
/// filtrar SystemComponent nem exigir UninstallString), pacotes da Microsoft
/// Store (Appx/MSIX), atalhos do Menu Iniciar/Área de Trabalho e seus alvos,
/// processos rodando e serviços. Devolve (tokens de nome, caminhos).
fn known_program_markers() -> (Vec<String>, Vec<String>) {
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$caminhos=@('HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*')
Get-ItemProperty $caminhos | ForEach-Object { "$($_.DisplayName)`t$($_.Publisher)`t$($_.InstallLocation)" }
Get-AppxPackage | ForEach-Object { "$($_.Name)`t$($_.Publisher)`t$($_.InstallLocation)" }
$shell=New-Object -ComObject WScript.Shell
$pastas=@("$env:USERPROFILE\Desktop","C:\Users\Public\Desktop","$env:APPDATA\Microsoft\Windows\Start Menu\Programs","C:\ProgramData\Microsoft\Windows\Start Menu\Programs")
foreach($pasta in $pastas){
  Get-ChildItem $pasta -Recurse -Filter *.lnk -ErrorAction SilentlyContinue | ForEach-Object {
    "$($_.BaseName)`t`t$($shell.CreateShortcut($_.FullName).TargetPath)"
  }
}
Get-Process | ForEach-Object { "$($_.ProcessName)`t`t$($_.Path)" }
Get-CimInstance Win32_Service | ForEach-Object { "$($_.Name) $($_.DisplayName)`t`t$($_.PathName)" }
"#;
    let mut tokens: Vec<String> = Vec::new();
    let mut paths: Vec<String> = Vec::new();
    if let Ok(out) = run_ps(script) {
        for line in out.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            for (i, field) in fields.iter().enumerate() {
                let field = field.trim().trim_matches('"');
                if field.is_empty() {
                    continue;
                }
                for token in field.split(|c: char| !c.is_alphanumeric()) {
                    let token = token.to_lowercase();
                    if token.len() >= 4 && !tokens.contains(&token) {
                        tokens.push(token);
                    }
                }
                if i == 2 && field.contains(":\\") {
                    let clean = field
                        .split(" -")
                        .next()
                        .unwrap_or(field)
                        .trim()
                        .trim_matches('"')
                        .to_lowercase();
                    if !clean.is_empty() && !paths.contains(&clean) {
                        paths.push(clean);
                    }
                }
            }
        }
    }
    (tokens, paths)
}

/// Procura o que sobrou de um programa específico depois de desinstalar.
fn scan_program_residues(prog: &InstalledProgram) -> Vec<Residue> {
    let mut residues: Vec<Residue> = Vec::new();
    let tokens = name_tokens(&prog.name, &prog.publisher);
    let protected_folders = [
        "microsoft", "windows", "commonfiles", "internetexplorer", "windowsdefender",
        "windowspowershell", "windowsapps", "system32", "syswow64", "temp", "packages",
        "google", "mozilla", "nvidia", "amd", "intel", "steam", "epicgames",
    ];

    // Pasta de instalação que sobrou
    if !prog.install_location.is_empty() {
        let loc = PathBuf::from(&prog.install_location);
        if loc.exists() && loc.parent().is_some() {
            residues.push((
                "pasta".into(),
                format!(
                    "Pasta de instalação restante ({:.1} MB): {}",
                    folder_size_mb(&loc),
                    loc.display()
                ),
                loc.to_string_lossy().into(),
            ));
        }
    }

    // Pastas com o nome do programa/fabricante nos lugares clássicos
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramData", "LOCALAPPDATA", "APPDATA"] {
        if let Ok(v) = std::env::var(var) {
            roots.push(PathBuf::from(v));
        }
    }
    for root in &roots {
        if let Ok(entries) = std::fs::read_dir(root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let folder_norm = normalize(&entry.file_name().to_string_lossy());
                if folder_norm.len() < 4 || protected_folders.contains(&folder_norm.as_str()) {
                    continue;
                }
                if tokens.iter().any(|t| folder_norm.contains(t.as_str())) {
                    let target = path.to_string_lossy().to_string();
                    if !residues.iter().any(|(_, _, t)| t == &target) {
                        residues.push((
                            "pasta".into(),
                            format!(
                                "Pasta restante ({:.1} MB): {}",
                                folder_size_mb(&path),
                                path.display()
                            ),
                            target,
                        ));
                    }
                }
            }
        }
    }

    // Chaves de registro do programa/fabricante
    let mut reg_candidates: Vec<String> = Vec::new();
    if !prog.registry_key.is_empty() {
        reg_candidates.push(prog.registry_key.clone());
    }
    for hive in ["HKCU", "HKLM"] {
        if !prog.publisher.is_empty() && normalize(&prog.publisher) != "microsoft" {
            reg_candidates.push(format!(r"{hive}\Software\{}\{}", prog.publisher, prog.name));
        }
        reg_candidates.push(format!(r"{hive}\Software\{}", prog.name));
    }
    for key in reg_candidates {
        if run_cmd("reg", &["query", &key]).is_ok()
            && !residues.iter().any(|(_, _, t)| t == &key)
        {
            residues.push((
                "registro".into(),
                format!("Chave de registro restante: {key}"),
                key,
            ));
        }
    }

    // Atalhos com o nome do programa
    let mut shortcut_roots: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("USERPROFILE") {
        shortcut_roots.push(PathBuf::from(&home).join("Desktop"));
        shortcut_roots.push(
            PathBuf::from(&home)
                .join("AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs"),
        );
    }
    shortcut_roots.push(PathBuf::from(r"C:\Users\Public\Desktop"));
    shortcut_roots.push(PathBuf::from(
        r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs",
    ));
    fn walk_shortcuts(
        dir: &PathBuf,
        tokens: &[String],
        residues: &mut Vec<Residue>,
        depth: usize,
    ) {
        if depth > 4 {
            return;
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk_shortcuts(&path, tokens, residues, depth + 1);
                } else if path
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase() == "lnk")
                    .unwrap_or(false)
                {
                    let file_norm = normalize(&entry.file_name().to_string_lossy());
                    if tokens.iter().any(|t| file_norm.contains(t.as_str())) {
                        let target = path.to_string_lossy().to_string();
                        if !residues.iter().any(|(_, _, t)| t == &target) {
                            residues.push((
                                "atalho".into(),
                                format!("Atalho restante: {}", path.display()),
                                target,
                            ));
                        }
                    }
                }
            }
        }
    }
    for root in &shortcut_roots {
        walk_shortcuts(root, &tokens, &mut residues, 0);
    }
    residues
}

/// Varredura geral: resíduo de desinstalações antigas.
fn scan_general_residues() -> Vec<Residue> {
    let mut residues: Vec<Residue> = Vec::new();
    if !cfg!(windows) {
        return residues;
    }
    // Entradas quebradas, inicialização quebrada e atalhos quebrados (PowerShell)
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$caminhos=@('HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*')
Get-ItemProperty $caminhos | Where-Object { $_.DisplayName } | ForEach-Object {
  $loc=$_.InstallLocation
  if($loc -and -not (Test-Path $loc)){
    $reg=$_.PSPath -replace '^Microsoft\.PowerShell\.Core\\Registry::',''
    "registro`tEntrada de desinstalação quebrada: $($_.DisplayName) (pasta sumiu: $loc)`t$reg"
  }
}
Get-CimInstance Win32_StartupCommand | ForEach-Object {
  $cmd=$_.Command -replace '^"([^"]+)".*','$1' -replace '^([^\s]+).*','$1'
  if($cmd -like '*:\*' -and -not (Test-Path $cmd)){
    "inicializacao`tInicialização quebrada: $($_.Name) aponta para arquivo que não existe ($cmd)`t$($_.Location)|$($_.Name)"
  }
}
$shell=New-Object -ComObject WScript.Shell
$pastas=@("$env:USERPROFILE\Desktop","C:\Users\Public\Desktop","$env:APPDATA\Microsoft\Windows\Start Menu\Programs","C:\ProgramData\Microsoft\Windows\Start Menu\Programs")
foreach($pasta in $pastas){
  Get-ChildItem $pasta -Recurse -Filter *.lnk -ErrorAction SilentlyContinue | ForEach-Object {
    $alvo=$shell.CreateShortcut($_.FullName).TargetPath
    if($alvo -and $alvo -like '*:\*' -and -not (Test-Path $alvo)){
      "atalho`tAtalho quebrado: $($_.FullName) → $alvo`t$($_.FullName)"
    }
  }
}
"#;
    if let Ok(out) = run_ps(script) {
        for line in out.lines() {
            let f: Vec<&str> = line.splitn(3, '\t').collect();
            if f.len() == 3 {
                residues.push((f[0].trim().into(), f[1].trim().into(), f[2].trim().into()));
            }
        }
    }

    // Pastas órfãs prováveis em AppData/ProgramData (sem programa instalado
    // correspondente e sem mexer há mais de 30 dias) — marcadas como
    // "possível" para o usuário conferir antes de apagar.
    // Programa vivo não é órfã: cruza registro inteiro, pacotes da loja,
    // atalhos, processos e serviços (o Claude instalado já foi acusado aqui).
    let (known, known_paths) = known_program_markers();
    let ignored = ignored_residue_paths();
    let protected = [
        "microsoft", "windows", "google", "mozilla", "nvidia", "amd", "intel", "steam",
        "discord", "spotify", "packages", "temp", "cache", "crashpad", "squirreltemp",
        "comms", "connecteddevicesplatform", "d3dscache", "fontconfig", "pip", "npm",
        "nuget", "yarn", "cargo", "rustup", "code", "obs-studio", "obsstudio",
    ];
    let cutoff = SystemTime::now() - Duration::from_secs(30 * 24 * 3600);
    for var in ["LOCALAPPDATA", "APPDATA", "ProgramData"] {
        let Ok(root) = std::env::var(var) else { continue };
        let root = PathBuf::from(root);
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let folder_norm = normalize(&entry.file_name().to_string_lossy());
                let path_lower = path.to_string_lossy().to_lowercase();
                if folder_norm.len() < 4
                    || protected.contains(&folder_norm.as_str())
                    || ignored.contains(&path_lower)
                    || known.iter().any(|k| {
                        !k.is_empty()
                            && (folder_norm == *k
                                || folder_norm.contains(k.as_str())
                                || k.contains(&folder_norm))
                    })
                    || known_paths.iter().any(|known_path| {
                        known_path.starts_with(&path_lower)
                            || path_lower.starts_with(known_path.as_str())
                    })
                {
                    continue;
                }
                // "Sem uso" pelo arquivo mais recente DENTRO da pasta, nunca
                // pela data da pasta de topo. Sem conseguir medir, não acusa.
                let old = folder_newest_activity(&path)
                    .map(|newest| newest < cutoff)
                    .unwrap_or(false);
                if old {
                    residues.push((
                        "orfa".into(),
                        format!(
                            "Possível resíduo (pasta órfã, {}, sem arquivo alterado há +30 dias — confira): {}",
                            format_size_mb(folder_size_mb(&path)),
                            path.display()
                        ),
                        path.to_string_lossy().into(),
                    ));
                }
            }
        }
    }

    // Pastas de jogo na Steam sem manifesto: o jogo foi desinstalado (ou
    // nunca terminou de instalar) e a pasta ficou ocupando disco. Quem
    // está instalado tem appmanifest_*.acf com "installdir" apontando
    // para a pasta; sem manifesto, não está instalado.
    residues.extend(steam_orphan_folders(&ignored));
    residues
}

/// Valor entre aspas depois de uma chave num arquivo .acf/.vdf da Steam:
/// `"installdir"  "Cyberpunk 2077"` -> `Cyberpunk 2077`.
fn vdf_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let quoted_key = format!("\"{key}\"");
    let after_key = &text[text.find(&quoted_key)? + quoted_key.len()..];
    let start = after_key.find('"')? + 1;
    let end = after_key[start..].find('"')? + start;
    Some(&after_key[start..end])
}

/// Todas as bibliotecas Steam: a principal e as do libraryfolders.vdf.
fn steam_library_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(base) = std::env::var(var) {
            let steam = PathBuf::from(base).join("Steam");
            if steam.join("steamapps").is_dir() && !roots.contains(&steam) {
                roots.push(steam);
            }
        }
    }
    let mut extra: Vec<PathBuf> = Vec::new();
    for root in &roots {
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = std::fs::read_to_string(&vdf) {
            let mut rest = text.as_str();
            while let Some(pos) = rest.find("\"path\"") {
                rest = &rest[pos..];
                match vdf_value(rest, "path") {
                    Some(path) => {
                        // No .vdf o caminho vem com barra dupla escapada.
                        let lib = PathBuf::from(path.replace("\\\\", "\\"));
                        if lib.join("steamapps").is_dir() {
                            extra.push(lib);
                        }
                        rest = &rest[6..];
                    }
                    None => break,
                }
            }
        }
    }
    for lib in extra {
        if !roots.contains(&lib) {
            roots.push(lib);
        }
    }
    roots
}

/// Pastas em steamapps\\common sem appmanifest correspondente.
fn steam_orphan_folders(ignored: &[String]) -> Vec<Residue> {
    // Pastas compartilhadas da própria Steam: nunca são resíduo.
    let shared = ["steamworks shared", "steam controller configs"];
    let mut out: Vec<Residue> = Vec::new();
    for root in steam_library_roots() {
        let steamapps = root.join("steamapps");
        let mut installed_dirs: Vec<String> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&steamapps) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.starts_with("appmanifest_") && name.ends_with(".acf") {
                    if let Ok(text) = std::fs::read_to_string(entry.path()) {
                        if let Some(dir) = vdf_value(&text, "installdir") {
                            installed_dirs.push(dir.trim().to_lowercase());
                        }
                    }
                }
            }
        }
        let common = steamapps.join("common");
        if let Ok(entries) = std::fs::read_dir(&common) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let folder = entry.file_name().to_string_lossy().into_owned();
                let folder_lower = folder.trim().to_lowercase();
                let path_lower = path.to_string_lossy().to_lowercase();
                if shared.contains(&folder_lower.as_str())
                    || installed_dirs.contains(&folder_lower)
                    || ignored.contains(&path_lower)
                {
                    continue;
                }
                out.push((
                    "orfa".into(),
                    format!(
                        "Pasta de jogo Steam sem manifesto — jogo não instalado, {} ocupando disco (confira): {}",
                        format_size_mb(folder_size_mb(&path)),
                        path.display()
                    ),
                    path.to_string_lossy().into(),
                ));
            }
        }
    }
    out
}

/// Este resíduo precisa de administrador para apagar?
fn residue_needs_admin(kind: &str, target: &str) -> bool {
    let t = target.to_lowercase();
    match kind {
        "registro" => t.starts_with("hklm") || t.starts_with("hkey_local_machine"),
        "inicializacao" => t.starts_with("hklm") || t.starts_with("hkey_local_machine"),
        _ => {
            t.starts_with("c:\\program files")
                || t.starts_with("c:\\programdata")
                || t.starts_with("c:\\users\\public")
                || t.starts_with("c:\\windows")
        }
    }
}

fn delete_path_force(path: &PathBuf) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    // PowerShell com -Force apaga também arquivo somente-leitura.
    let script = format!(
        "Remove-Item -LiteralPath {} -Recurse -Force -ErrorAction Stop",
        ps_quote(&path.to_string_lossy())
    );
    match run_ps(&script) {
        Ok(_) => Ok(()),
        Err(e) => {
            // Segunda tentativa pela biblioteca padrão.
            let fallback = if path.is_dir() {
                std::fs::remove_dir_all(path)
            } else {
                std::fs::remove_file(path)
            };
            match fallback {
                Ok(()) => Ok(()),
                Err(_) => Err(e),
            }
        }
    }
}

/// Apaga os resíduos listados, com trava de segurança nos caminhos.
/// Devolve (mensagem, resíduos que ficaram: falhas e órfãs mantidas).
fn clean_residues(residues: &[Residue], include_orphans: bool) -> (String, Vec<Residue>) {
    let mut done = 0usize;
    let mut done_labels: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    let mut remaining: Vec<Residue> = Vec::new();
    let mut skipped_orphans = 0usize;
    let allowed_roots: Vec<PathBuf> = [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramData",
        "LOCALAPPDATA",
        "APPDATA",
        "USERPROFILE",
    ]
    .iter()
    .filter_map(|v| std::env::var(v).ok())
    .map(PathBuf::from)
    .collect();
    let protected_exact = [
        "c:\\",
        "c:\\windows",
        "c:\\program files",
        "c:\\program files (x86)",
        "c:\\programdata",
        "c:\\users",
        "c:\\users\\public",
    ];

    for residue in residues {
        let (kind, label, target) = residue;
        if kind == "orfa" && !include_orphans {
            skipped_orphans += 1;
            remaining.push(residue.clone());
            continue;
        }
        let result: Result<(), String> = match kind.as_str() {
            "pasta" | "orfa" => {
                let path = PathBuf::from(target);
                let lower = target.to_lowercase();
                let inside = allowed_roots
                    .iter()
                    .any(|root| path.starts_with(root) && path != *root);
                // Pasta de instalação pode ficar em outro disco (D:\Jogos\...):
                // libera se não for raiz nem pasta do sistema.
                let deep_enough = path.components().count() >= 2;
                let protected = protected_exact.contains(&lower.trim_end_matches('\\'))
                    || lower.starts_with("c:\\windows\\");
                if protected || !deep_enough {
                    Err("caminho protegido do sistema, não apaguei".into())
                } else if inside || deep_enough {
                    delete_path_force(&path)
                } else {
                    Err("caminho fora das áreas permitidas, não apaguei".into())
                }
            }
            "atalho" | "arquivo" => delete_path_force(&PathBuf::from(target)),
            "registro" => {
                let t = target.to_lowercase();
                let allowed = t.contains("currentversion\\uninstall")
                    || t.starts_with("hkcu\\software\\")
                    || t.starts_with("hklm\\software\\")
                    || t.starts_with("hkey_current_user\\software\\")
                    || t.starts_with("hkey_local_machine\\software\\");
                if allowed {
                    run_cmd("reg", &["delete", target, "/f"]).map(|_| ())
                } else {
                    Err("chave fora das áreas permitidas, não apaguei".into())
                }
            }
            "inicializacao" => {
                // alvo: "HKCU\...\Run|Nome", "HKU\<SID>\...\Run|Nome" ou "Startup|Nome"
                let mut parts = target.splitn(2, '|');
                let location = parts.next().unwrap_or("");
                let name = parts.next().unwrap_or("");
                let loc_lower = location.to_lowercase();
                if loc_lower.starts_with("hkcu")
                    || loc_lower.starts_with("hklm")
                    || loc_lower.starts_with("hku\\")
                    || loc_lower.starts_with("hkey_")
                {
                    run_cmd("reg", &["delete", location, "/v", name, "/f"]).map(|_| ())
                } else if loc_lower.contains("startup") {
                    // Item da pasta Inicializar: apaga o atalho com esse nome.
                    let mut deleted = false;
                    let mut folders: Vec<PathBuf> = Vec::new();
                    if let Ok(appdata) = std::env::var("APPDATA") {
                        folders.push(PathBuf::from(appdata).join(
                            "Microsoft\\Windows\\Start Menu\\Programs\\Startup",
                        ));
                    }
                    folders.push(PathBuf::from(
                        r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\StartUp",
                    ));
                    for folder in folders {
                        if let Ok(entries) = std::fs::read_dir(&folder) {
                            for entry in entries.flatten() {
                                let file_name = entry.file_name().to_string_lossy().to_string();
                                if normalize(&file_name).contains(&normalize(name)) {
                                    if delete_path_force(&entry.path()).is_ok() {
                                        deleted = true;
                                    }
                                }
                            }
                        }
                    }
                    if deleted {
                        Ok(())
                    } else {
                        Err("atalho não encontrado na pasta Inicializar".into())
                    }
                } else {
                    Err(format!("local de inicialização não reconhecido: {location}"))
                }
            }
            _ => Err("tipo desconhecido".into()),
        };
        match result {
            Ok(()) => {
                done += 1;
                done_labels.push(format!("• apagado: {label}"));
            }
            Err(e) => {
                failed.push(format!("• {label} — {e}"));
                remaining.push(residue.clone());
            }
        }
    }
    let mut msg = format!("🧹 Resíduos limpos: {done} item(ns) apagado(s).");
    if !done_labels.is_empty() {
        msg.push_str(&format!("\n{}", done_labels.join("\n")));
    }
    if skipped_orphans > 0 {
        msg.push_str(&format!(
            "\n{skipped_orphans} pasta(s) órfã(s) possível(is) foram mantidas — use o botão específico se conferir e quiser apagar."
        ));
    }
    if !failed.is_empty() {
        msg.push_str(&format!(
            "\nNão deu para apagar {} item(ns) (continuam na lista para tentar de novo):\n{}",
            failed.len(),
            failed.join("\n")
        ));
    }
    (msg, remaining)
}

/// Limpa resíduos que exigem administrador: relança o próprio app elevado
/// (UAC) em modo ajudante, espera terminar e traz o resultado.
fn run_elevated_residue_clean(
    residues: &[Residue],
    include_orphans: bool,
) -> Result<(String, Vec<Residue>), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let temp = std::env::temp_dir().join(format!(
        "otimizador-covil-residuos-{}.txt",
        std::process::id()
    ));
    let mut content = String::new();
    for (kind, label, target) in residues {
        content.push_str(&format!(
            "{}\t{}\t{}\n",
            kind,
            label.replace(['\t', '\n'], " "),
            target
        ));
    }
    std::fs::write(&temp, content).map_err(|e| e.to_string())?;
    let script = format!(
        "$p=Start-Process -FilePath {} -ArgumentList '--limpar-residuos',{},'{}' -Verb RunAs -Wait -PassThru -WindowStyle Hidden; \"codigo=$($p.ExitCode)\"",
        ps_quote(&exe.to_string_lossy()),
        ps_quote(&temp.to_string_lossy()),
        if include_orphans { "1" } else { "0" }
    );
    run_ps(&script).map_err(|e| {
        format!("Não consegui elevar para limpar (UAC recusado?): {e}")
    })?;
    let result_path = format!("{}.resultado", temp.to_string_lossy());
    let remaining_path = format!("{}.restantes", temp.to_string_lossy());
    let message = std::fs::read_to_string(&result_path)
        .map_err(|_| "O ajudante elevado não devolveu resultado.".to_string())?;
    let mut remaining: Vec<Residue> = Vec::new();
    if let Ok(text) = std::fs::read_to_string(&remaining_path) {
        for line in text.lines() {
            let f: Vec<&str> = line.splitn(3, '\t').collect();
            if f.len() == 3 {
                remaining.push((f[0].into(), f[1].into(), f[2].into()));
            }
        }
    }
    let _ = std::fs::remove_file(&temp);
    let _ = std::fs::remove_file(&result_path);
    let _ = std::fs::remove_file(&remaining_path);
    Ok((message, remaining))
}

/// Modo ajudante elevado: --limpar-residuos <arquivo> <0|1>
fn residue_helper_mode() -> bool {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 || args[1] != "--limpar-residuos" {
        return false;
    }
    let file = &args[2];
    let include_orphans = args[3] == "1";
    let mut residues: Vec<Residue> = Vec::new();
    if let Ok(text) = std::fs::read_to_string(file) {
        for line in text.lines() {
            let f: Vec<&str> = line.splitn(3, '\t').collect();
            if f.len() == 3 {
                residues.push((f[0].into(), f[1].into(), f[2].into()));
            }
        }
    }
    let (message, remaining) = clean_residues(&residues, include_orphans);
    let _ = std::fs::write(format!("{file}.resultado"), message);
    let mut rest = String::new();
    for (kind, label, target) in &remaining {
        rest.push_str(&format!("{kind}\t{label}\t{target}\n"));
    }
    let _ = std::fs::write(format!("{file}.restantes"), rest);
    true
}

/// Separa "executável + argumentos" de uma UninstallString do registro.
/// Aceita caminho entre aspas e caminho sem aspas com espaços (termina em
/// .exe/.msi/.bat/.cmd). Devolve None se não der para separar com segurança.
fn split_uninstall_command(command: &str) -> Option<(String, String)> {
    let command = command.trim();
    if command.is_empty() {
        return None;
    }
    if let Some(rest) = command.strip_prefix('"') {
        let (exe, args) = rest.split_once('"')?;
        return Some((exe.trim().to_string(), args.trim().to_string()));
    }
    let lower = command.to_lowercase();
    for ext in [".exe", ".msi", ".bat", ".cmd"] {
        if let Some(pos) = lower.find(ext) {
            let end = pos + ext.len();
            // O que vem depois da extensão tem que ser espaço ou fim.
            if end == command.len() || command[end..].starts_with(char::is_whitespace) {
                return Some((
                    command[..end].trim().to_string(),
                    command[end..].trim().to_string(),
                ));
            }
        }
    }
    // Sem extensão reconhecível: primeiro token é o programa.
    match command.split_once(char::is_whitespace) {
        Some((exe, args)) => Some((exe.trim().to_string(), args.trim().to_string())),
        None => Some((command.to_string(), String::new())),
    }
}

/// Quebra a linha de argumentos do jeito que o Windows quebra
/// (CommandLineToArgvW): aspas agrupam, barra antes de aspas escapa.
fn split_windows_args(args: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = args.chars().peekable();
    let mut has_current = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let mut count = 1;
                while chars.peek() == Some(&'\\') {
                    chars.next();
                    count += 1;
                }
                if chars.peek() == Some(&'"') {
                    for _ in 0..count / 2 {
                        current.push('\\');
                    }
                    if count % 2 == 1 {
                        current.push('"');
                        chars.next();
                    }
                    has_current = true;
                } else {
                    for _ in 0..count {
                        current.push('\\');
                    }
                    has_current = true;
                }
            }
            '"' => {
                in_quotes = !in_quotes;
                has_current = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_current {
                    out.push(std::mem::take(&mut current));
                    has_current = false;
                }
            }
            c => {
                current.push(c);
                has_current = true;
            }
        }
    }
    if has_current {
        out.push(current);
    }
    out
}

/// Roda o desinstalador SEM janela preta de cmd: lança o executável direto e
/// espera, avisando o andamento a cada 30s. Só cai para cmd (oculto) se o
/// comando for .bat/.cmd ou tiver operador de shell. Devolve a descrição do
/// resultado (código de saída ou o que aconteceu).
fn run_uninstaller(command: &str, quiet: bool, progress: &dyn Fn(String)) -> Result<String, String> {
    let (exe, args) = split_uninstall_command(command)
        .ok_or_else(|| "não consegui interpretar o comando de desinstalação".to_string())?;
    let exe_lower = exe.to_lowercase();
    let needs_shell = exe_lower.ends_with(".bat")
        || exe_lower.ends_with(".cmd")
        || command.contains("&&")
        || command.contains("||")
        || command.contains(" >")
        || command.contains(" |");
    let started = std::time::Instant::now();
    let mut last_notice = std::time::Instant::now();
    let mut wait_child = |child: &mut std::process::Child| -> Result<String, String> {
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    return Ok(match status.code() {
                        Some(code) => format!("código {code}"),
                        None => "terminou sem código".to_string(),
                    });
                }
                Ok(None) => {
                    if started.elapsed() > Duration::from_secs(15 * 60) {
                        return Err(
                            "o desinstalador passou de 15 minutos e continua aberto; \
                             conclua ou cancele na janela dele e confira a lista depois"
                                .to_string(),
                        );
                    }
                    if last_notice.elapsed() >= Duration::from_secs(30) {
                        last_notice = std::time::Instant::now();
                        progress(format!(
                            "… ainda desinstalando ({}s) — sem janela preta, é o desinstalador trabalhando{}",
                            started.elapsed().as_secs(),
                            if quiet { " em silêncio" } else { "" }
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(500));
                }
                Err(e) => return Err(format!("perdi o desinstalador de vista: {e}")),
            }
        }
    };

    if needs_shell {
        // Último recurso, e mesmo assim o cmd fica OCULTO.
        let script = format!(
            "$p=Start-Process cmd.exe -ArgumentList '/c',{} -Wait -PassThru -WindowStyle Hidden; \"codigo=$($p.ExitCode)\"",
            ps_quote(command)
        );
        return run_ps(&script).map(|out| out.replace("codigo=", "código "));
    }

    let mut cmd = Command::new(&exe);
    cmd.args(split_windows_args(&args));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if quiet {
            // Desinstalação silenciosa não abre console nenhum.
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
    }
    match cmd.spawn() {
        Ok(mut child) => wait_child(&mut child),
        Err(e) if e.raw_os_error() == Some(740) => {
            // ERROR_ELEVATION_REQUIRED: o desinstalador pede administrador.
            progress("… o desinstalador pediu administrador (UAC) — aprove para ele continuar".into());
            let script = if args.is_empty() {
                format!(
                    "$p=Start-Process {} -Verb RunAs -Wait -PassThru; \"codigo=$($p.ExitCode)\"",
                    ps_quote(&exe)
                )
            } else {
                format!(
                    "$p=Start-Process {} -ArgumentList {} -Verb RunAs -Wait -PassThru; \"codigo=$($p.ExitCode)\"",
                    ps_quote(&exe),
                    ps_quote(&args)
                )
            };
            run_ps(&script).map(|out| out.replace("codigo=", "código "))
        }
        Err(e) => Err(format!("não consegui abrir o desinstalador ({exe}): {e}")),
    }
}

/// Roda o winget sem elevacao mesmo quando o app esta elevado:
/// pacote de escopo do usuario nao desinstala nem atualiza como
/// administrador (erro real do Deno, 22/12/2026).
const WINGET_USUARIO_PS: &str = r#"
function Rodar-WingetUsuario($argumentos){
  $admin=([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
  if(-not $admin){
    return (& winget $argumentos 2>&1 | Out-String)
  }
  $tmp=Join-Path $env:TEMP ('covil-winget-' + (Get-Date -Format 'HHmmssfff') + '.txt')
  $cmd="cmd /c winget $($argumentos -join ' ') > `"$tmp`" 2>&1"
  $p=Start-Process runas.exe -ArgumentList '/trustlevel:0x20000', $cmd -Wait -PassThru -WindowStyle Hidden
  if(Test-Path $tmp){ $saida=Get-Content $tmp -Raw; Remove-Item $tmp -Force; return $saida }
  return ''
}
"#;

/// Desinstala pelo desinstalador oficial do programa, espera terminar e
/// já procura o resíduo que sobrou. Devolve (mensagem, resíduos).
fn uninstall_program(prog: &InstalledProgram, progress: &dyn Fn(String)) -> (String, Vec<Residue>) {
    if !cfg!(windows) {
        return ("Desinstalar só funciona no Windows.".into(), Vec::new());
    }
    // Edge pela desinstalação comum recusa (código 93) e volta na
    // atualização do Windows. O caminho dele é o botão do Debloat,
    // que força a remoção e trava o retorno.
    if prog.name.trim().eq_ignore_ascii_case("Microsoft Edge") {
        return (
            "⚠ O Microsoft Edge não sai pela desinstalação comum — ele recusa (código 93) e volta na atualização do Windows.\nUse a aba “Debloat e drivers” → “Remover Microsoft Edge”: lá a remoção é forçada pelo desinstalador oficial e o retorno automático fica travado por política.".into(),
            Vec::new(),
        );
    }
    // Pacote portatil do winget (ex.: Deno em
    // AppData\Local\Microsoft\WinGet\Packages\DenoLand.Deno_...):
    // o desinstalador registrado falha; quem remove e o proprio winget,
    // pelo ID do pacote tirado do nome da pasta.
    let winget_id = [&prog.install_location, &prog.size_location]
        .iter()
        .find_map(|loc| {
            let pos = loc.to_lowercase().find("\\winget\\packages\\")?;
            let resto = &loc[pos + 17..];
            let pasta = resto.split('\\').next()?;
            let id = pasta.split("_Microsoft.Winget").next()?;
            if id.contains('.') {
                Some(id.to_string())
            } else {
                None
            }
        });
    if let Some(id) = winget_id {
        progress(format!(
            "… “{}” é pacote portátil do winget; desinstalando pelo winget ({id})",
            prog.name
        ));
        let script = format!(
            "{}\n$saida=Rodar-WingetUsuario @('uninstall','--id',{},'--silent','--accept-source-agreements'); $saida.Trim()",
            WINGET_USUARIO_PS,
            ps_quote(&id)
        );
        let result = run_ps(&script);
        for _ in 0..15 {
            if run_cmd("reg", &["query", &prog.registry_key]).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        if run_cmd("reg", &["query", &prog.registry_key]).is_ok() {
            let detail = match &result {
                Ok(out) => out.clone(),
                Err(e) => e.clone(),
            };
            return (
                format!(
                    "⚠ Desinstalação de “{}” pelo winget NÃO confirmada: a entrada continua no registro. Saída do winget: {detail}",
                    prog.name
                ),
                Vec::new(),
            );
        }
        let residues = scan_program_residues(prog);
        let mut msg = format!(
            "✓ “{}” desinstalado pelo winget ({id}) e a entrada saiu do registro.",
            prog.name
        );
        if residues.is_empty() {
            msg.push_str("\n🛡 Nenhum resíduo dele encontrado: desinstalação limpa.");
        } else {
            msg.push_str(&format!(
                "\n⚠ Sobraram {} resíduo(s) dele — veja a lista abaixo e use “Limpar resíduos” para apagar sem deixar rastro.",
                residues.len()
            ));
        }
        return (msg, residues);
    }
    let quiet = !prog.quiet_uninstall_string.is_empty();
    let command = if quiet {
        prog.quiet_uninstall_string.clone()
    } else {
        // MSI: /I vira /X (desinstalar) com interface passiva
        let lower = prog.uninstall_string.to_lowercase();
        if lower.contains("msiexec") && lower.contains("/i") {
            prog.uninstall_string
                .replace("/I", "/X")
                .replace("/i", "/X")
                + " /passive"
        } else {
            prog.uninstall_string.clone()
        }
    };
    if command.is_empty() {
        return (
            format!("✗ “{}” não tem desinstalador registrado.", prog.name),
            Vec::new(),
        );
    }
    if quiet {
        progress(format!(
            "… desinstalando “{}” em silêncio, sem assistente e sem janela preta — aguarde",
            prog.name
        ));
    }
    let result = run_uninstaller(&command, quiet, progress);
    // Alguns desinstaladores se relançam e o pai sai antes: espera a
    // entrada sumir do registro por até 60s.
    for _ in 0..30 {
        if run_cmd("reg", &["query", &prog.registry_key]).is_err() {
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    let still_registered = run_cmd("reg", &["query", &prog.registry_key]).is_ok();
    if still_registered {
        // Não declarar sucesso nem oferecer limpeza de resíduo de programa
        // que continua instalado.
        let detail = match &result {
            Ok(out) => format!(" O desinstalador terminou ({out}), mas"),
            Err(e) => format!(" ({e}) E"),
        };
        return (
            format!(
                "⚠ Desinstalação de “{}” NÃO confirmada.{detail} a entrada continua no registro — pode ter sido cancelada no assistente ou ainda estar terminando. Confira na lista (Atualizar lista) antes de tentar de novo; nenhum resíduo foi listado.",
                prog.name
            ),
            Vec::new(),
        );
    }
    let residues = scan_program_residues(prog);
    let mut msg = match result {
        Ok(out) => format!(
            "✓ “{}” desinstalado ({out}) e a entrada saiu do registro.",
            prog.name
        ),
        Err(e) => format!(
            "✓ “{}” saiu do registro, mas o desinstalador relatou: {e}",
            prog.name
        ),
    };
    if residues.is_empty() {
        msg.push_str("\n🛡 Nenhum resíduo dele encontrado: desinstalação limpa.");
    } else {
        msg.push_str(&format!(
            "\n⚠ Sobraram {} resíduo(s) dele — veja a lista abaixo e use “Limpar resíduos” para apagar sem deixar rastro.",
            residues.len()
        ));
    }
    (msg, residues)
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Texto de confirmação para ações destrutivas / administrativas.
fn confirm_text(id: &str) -> Option<&'static str> {
    match id {
        "clean_temp" => Some("Limpar arquivos temporários com mais de 1 dia?\nArquivos recentes e em uso serão mantidos."),
        "empty_recycle" => Some("Esvaziar a Lixeira agora?\nIsso apaga de vez o que está nela."),
        "restore_point" => Some("Criar um ponto de restauração agora?\nPode pedir permissão de administrador."),
        "sfc" => Some("Abrir a verificação de arquivos do Windows (SFC)?\nVai pedir administrador e demora alguns minutos."),
        "otimizacao_completa" => Some("Aplicar a otimização completa segura?\nLimpa temporários, limpa DNS, Alto desempenho, Modo de Jogo, transparência off, gravação em 2º plano off e aceleração do mouse off. Tudo reversível."),
        "hags_on" => Some("Ligar o agendamento de GPU (HAGS)?\nPrecisa de administrador e só vale depois de reiniciar o PC."),
        "dns_cloudflare" => Some("Trocar o DNS da rede ativa para Cloudflare (1.1.1.1)?\nPrecisa de administrador. Dá para voltar ao automático aqui mesmo."),
        "dns_auto" => Some("Voltar o DNS da rede ativa para o automático?\nPrecisa de administrador."),
        "net_optimize" => Some("Otimizar a rede agora?\nDesliga economia de energia da placa, flow control e interrupt moderation, liga RSS/QoS e ajusta o TCP. Backup antes, reversível no botão Restaurar rede. A conexão pode cair por alguns segundos — não faça durante live ou partida."),
        "net_restore" => Some("Restaurar a rede para os valores de antes da otimização?\nPrecisa de administrador. A conexão pode cair por alguns segundos."),
        "net_driver" => Some("Buscar e instalar o driver de rede mais novo para a sua placa?\nEle analisa a máquina, consulta o fabricante (ASUS: download direto oficial, com SHA-256 conferido), cria ponto de restauração, exporta o driver atual e instala. A conexão cai por alguns segundos — não faça durante live ou partida."),
        "clean_deep" => Some("Limpeza profunda agora?\nTemporários, Lixeira, miniaturas, Delivery Optimization e cache do Windows Update. O serviço do Update é parado e reiniciado no processo."),
        "debloat_remove" => Some("Remover o bloatware pré-instalado da lista segura?\nNotícias, clima, Clipchamp, Teams pessoal, Copilot, Cortana, Widgets, Solitaire e joguinhos de fábrica. Xbox, Game Bar, Loja, Spotify e utilitários ficam. Tudo pode voltar pela Microsoft Store."),
        "edge_remove" => Some("Remover o Microsoft Edge deste PC e travar o retorno automático?\n\nUse só se você já tem outro navegador (Chrome, Firefox...) como principal. O WebView2 fica e continua atualizando, porque outros programas dependem dele.\n\nAtualização grande de recursos do Windows ainda pode trazer o Edge de volta; se trouxer, remova de novo aqui. Reinstalar por vontade própria: microsoft.com/edge."),
        "windows_update_pause" => Some("Pausar ou retomar o Windows Update?\n\nSe estiver ativo, pausa por 35 dias: nada baixa nem instala nesse período, nem correção de segurança — use quando uma atualização quebrou algo e você quer esperar a Microsoft corrigir.\n\nSe já estiver pausado, este botão retoma na hora. Desativar de vez não é oferecido de propósito: PC sem correção de segurança vira alvo, e o Windows reativa sozinho mesmo assim."),
        "winget_upgrade_all" => Some("Atualizar TODOS os aplicativos pelo winget agora?\nRoda como administrador (UAC), porque parte dos programas só atualiza assim. Pode demorar e alguns programas vão fechar/reabrir durante a atualização. Salve seu trabalho antes."),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Interface nativa Win32 (janela própria, nada de navegador)
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod win {
    use super::{
        action_needs_admin, auto_restore_point, clean_residues, confirm_text, diagnostic,
        do_action, installed_programs, run_elevated_action,
        is_admin, is_modifying, mark_protected_cache, residue_needs_admin, run_ps,
        run_elevated_residue_clean, scan_general_residues, startup_items, startup_source_label, toggle_startup,
        folder_size_mb_capped, format_size_mb, ignore_residue_path, save_measured_size,
        uninstall_program,
        InstalledProgram, Residue,
    };
    use std::path::PathBuf;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Mutex;

    type HWND = *mut c_void;
    type HINSTANCE = *mut c_void;
    type HBRUSH = *mut c_void;
    type HFONT = *mut c_void;
    type HDC = *mut c_void;
    type WPARAM = usize;
    type LPARAM = isize;
    type LRESULT = isize;
    type UINT = u32;
    type BOOL = i32;
    type LPCWSTR = *const u16;

    #[repr(C)]
    struct WndClassW {
        style: u32,
        lpfn_wnd_proc: Option<extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: HINSTANCE,
        h_icon: *mut c_void,
        h_cursor: *mut c_void,
        hbr_background: HBRUSH,
        lpsz_menu_name: LPCWSTR,
        lpsz_class_name: LPCWSTR,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct Msg {
        hwnd: HWND,
        message: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
        time: u32,
        pt: Point,
        l_private: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct MinMaxInfo {
        reserved: Point,
        max_size: Point,
        max_position: Point,
        min_track_size: Point,
        max_track_size: Point,
    }
    #[repr(C)]
    struct DrawItemStruct {
        ctl_type: u32,
        ctl_id: u32,
        item_id: u32,
        item_action: u32,
        item_state: u32,
        hwnd_item: HWND,
        h_dc: HDC,
        rc_item: Rect,
        item_data: usize,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(wc: *const WndClassW) -> u16;
        fn CreateWindowExW(
            ex_style: u32, class_name: LPCWSTR, window_name: LPCWSTR, style: u32,
            x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: *mut c_void,
            instance: HINSTANCE, param: *mut c_void,
        ) -> HWND;
        fn DefWindowProcW(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT;
        fn GetMessageW(msg: *mut Msg, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
        fn TranslateMessage(msg: *const Msg) -> BOOL;
        fn DispatchMessageW(msg: *const Msg) -> LRESULT;
        fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
        fn UpdateWindow(hwnd: HWND) -> BOOL;
        fn EnableWindow(hwnd: HWND, enable: BOOL) -> BOOL;
        fn PostQuitMessage(code: i32);
        fn PostMessageW(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> BOOL;
        fn SendMessageW(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT;
        fn SetWindowTextW(hwnd: HWND, text: LPCWSTR) -> BOOL;
        fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
        fn MessageBoxW(hwnd: HWND, text: LPCWSTR, caption: LPCWSTR, ty: u32) -> i32;
        fn LoadCursorW(instance: HINSTANCE, name: LPCWSTR) -> *mut c_void;
        fn LoadIconW(instance: HINSTANCE, name: LPCWSTR) -> *mut c_void;
        fn InvalidateRect(hwnd: HWND, rect: *const Rect, erase: BOOL) -> BOOL;
        fn GetWindowTextLengthW(hwnd: HWND) -> i32;
        fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, repaint: BOOL) -> BOOL;
        fn FillRect(hdc: HDC, rect: *const Rect, brush: HBRUSH) -> i32;
        fn FrameRect(hdc: HDC, rect: *const Rect, brush: HBRUSH) -> i32;
        fn DrawTextW(hdc: HDC, text: LPCWSTR, count: i32, rect: *mut Rect, format: u32) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> HBRUSH;
        fn CreateFontW(
            h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32,
            strike: u32, charset: u32, out_prec: u32, clip_prec: u32, quality: u32,
            pitch_family: u32, face: LPCWSTR,
        ) -> HFONT;
        fn SetTextColor(hdc: HDC, color: u32) -> u32;
        fn SetBkMode(hdc: HDC, mode: i32) -> i32;
        fn DeleteObject(obj: *mut c_void) -> BOOL;
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }
    #[repr(C)]
    struct ProcessEntry32W {
        size: u32,
        cnt_usage: u32,
        process_id: u32,
        default_heap_id: usize,
        module_id: u32,
        cnt_threads: u32,
        parent_process_id: u32,
        pri_class_base: i32,
        flags: u32,
        exe_file: [u16; 260],
    }
    #[repr(C)]
    struct InitCommonControlsEx {
        size: u32,
        icc: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: LPCWSTR) -> HINSTANCE;
        fn GetSystemTimes(idle: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> BOOL;
        fn GlobalMemoryStatusEx(status: *mut MemoryStatusEx) -> BOOL;
        fn GetDiskFreeSpaceExW(
            path: LPCWSTR, free_available: *mut u64, total: *mut u64, total_free: *mut u64,
        ) -> BOOL;
        fn GetTickCount64() -> u64;
        fn CreateToolhelp32Snapshot(flags: u32, process_id: u32) -> *mut c_void;
        fn Process32FirstW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> BOOL;
        fn Process32NextW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> BOOL;
        fn CloseHandle(handle: *mut c_void) -> BOOL;
    }
    #[link(name = "comctl32")]
    extern "system" {
        fn InitCommonControlsEx(controls: *const InitCommonControlsEx) -> BOOL;
    }
    #[link(name = "pdh")]
    extern "system" {
        fn PdhOpenQueryW(data_source: LPCWSTR, user_data: usize, query: *mut *mut c_void) -> u32;
        fn PdhAddEnglishCounterW(
            query: *mut c_void, path: LPCWSTR, user_data: usize, counter: *mut *mut c_void,
        ) -> u32;
        fn PdhCollectQueryData(query: *mut c_void) -> u32;
        fn PdhGetFormattedCounterArrayW(
            counter: *mut c_void, format: u32, buffer_size: *mut u32, item_count: *mut u32,
            buffer: *mut c_void,
        ) -> u32;
    }
    #[repr(C)]
    struct PdhFmtCounterValue {
        status: u32,
        _pad: u32,
        double_value: f64,
    }
    #[repr(C)]
    struct PdhFmtCounterValueItem {
        name: *mut u16,
        value: PdhFmtCounterValue,
    }

    const WM_CREATE: UINT = 0x0001;
    const WM_DESTROY: UINT = 0x0002;
    const WM_COMMAND: UINT = 0x0111;
    const WM_DRAWITEM: UINT = 0x002B;
    const WM_CTLCOLORSTATIC: UINT = 0x0138;
    const WM_CTLCOLOREDIT: UINT = 0x0133;
    const WM_SETFONT: UINT = 0x0030;
    const WM_APP_LOG: UINT = 0x8000 + 1;
    const WM_APP_DIAG: UINT = 0x8000 + 2;
    const WM_APP_PROTECTION: UINT = 0x8000 + 3;
    const WM_APP_MONITOR: UINT = 0x8000 + 4;
    const WM_APP_STARTUP: UINT = 0x8000 + 5;
    const WM_APP_PROGRAMS: UINT = 0x8000 + 6;
    const WM_APP_RESIDUES: UINT = 0x8000 + 7;
    const WM_APP_UNINSTALL_DONE: UINT = 0x8000 + 8;
    const WM_APP_PROGRAM_SIZE: UINT = 0x8000 + 9;
    const WM_CTLCOLORLISTBOX: UINT = 0x0134;
    const LBS_NOTIFY: u32 = 0x0001;
    const LB_ADDSTRING: UINT = 0x0180;
    const LB_RESETCONTENT: UINT = 0x0184;
    const LB_GETCURSEL: UINT = 0x0188;
    const LB_SETHORIZONTALEXTENT: UINT = 0x0194;
    const LB_INSERTSTRING: UINT = 0x0181;
    const LB_DELETESTRING: UINT = 0x0182;
    const LB_SETCURSEL: UINT = 0x0186;
    const PBM_SETPOS: UINT = 0x0402;
    const PBM_SETRANGE32: UINT = 0x0406;
    const PBM_SETBARCOLOR: UINT = 0x0409;
    const PBM_SETBKCOLOR: UINT = 0x2001;
    const WS_OVERLAPPED: u32 = 0x0000_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_MINIMIZEBOX: u32 = 0x0002_0000;
    const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
    const WS_THICKFRAME: u32 = 0x0004_0000;
    const WM_SIZE: UINT = 0x0005;
    const WM_GETMINMAXINFO: UINT = 0x0024;
    const EM_REPLACESEL: UINT = 0x00C2;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_TABSTOP: u32 = 0x0001_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const WS_VSCROLL: u32 = 0x0020_0000;
    const WS_HSCROLL: u32 = 0x0010_0000;
    const BS_OWNERDRAW: u32 = 0x0000_000B;
    const BS_GROUPBOX: u32 = 0x0000_0007;
    const ES_MULTILINE: u32 = 0x0004;
    const ES_READONLY: u32 = 0x0800;
    const ES_AUTOVSCROLL: u32 = 0x0040;
    const EM_SETSEL: UINT = 0x00B1;
    const EM_SCROLLCARET: UINT = 0x00B7;
    const MB_YESNO: u32 = 0x0000_0004;
    const MB_ICONWARNING: u32 = 0x0000_0030;
    const IDYES: i32 = 6;
    const DT_CENTER: u32 = 0x0001;
    const DT_VCENTER: u32 = 0x0004;
    const DT_WORDBREAK: u32 = 0x0010;
    const ODS_SELECTED: u32 = 0x0001;
    const ODS_DISABLED: u32 = 0x0004;

    // Paleta oficial do Covil (COLORREF é 0x00BBGGRR)
    const fn rgb(r: u32, g: u32, b: u32) -> u32 {
        r | (g << 8) | (b << 16)
    }
    const BG: u32 = rgb(0x08, 0x00, 0x10); // preto místico
    const DEEP: u32 = rgb(0x20, 0x00, 0x40); // roxo profundo
    const VIOLET: u32 = rgb(0xA0, 0x10, 0xF0);
    const MAGENTA: u32 = rgb(0xE0, 0x00, 0xD5);
    const GOLD: u32 = rgb(0xFF, 0xB5, 0x2E);
    const LILAC: u32 = rgb(0xE8, 0xCF, 0xFF);
    const WARM: u32 = rgb(0xFF, 0xF4, 0xE8);

    static MAIN_HWND: AtomicUsize = AtomicUsize::new(0);
    static DIAG_HWND: AtomicUsize = AtomicUsize::new(0);
    static LOG_HWND: AtomicUsize = AtomicUsize::new(0);
    static LOG_TEXT: Mutex<String> = Mutex::new(String::new());
    static PROTECTED: AtomicBool = AtomicBool::new(false);
    static SORT_BY_SIZE: AtomicBool = AtomicBool::new(false);
    static PROTECTION_DONE: AtomicBool = AtomicBool::new(false);
    static BUTTON_HWNDS: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
    static PAGE_CONTROLS: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
    static BUILD_PAGE: AtomicUsize = AtomicUsize::new(0);
    static CURRENT_TAB: AtomicUsize = AtomicUsize::new(1);
    static SCORE_HWND: AtomicUsize = AtomicUsize::new(0);
    static RECO_HWND: AtomicUsize = AtomicUsize::new(0);
    static CPU_BAR: AtomicUsize = AtomicUsize::new(0);
    static CPU_LABEL: AtomicUsize = AtomicUsize::new(0);
    static RAM_BAR: AtomicUsize = AtomicUsize::new(0);
    static RAM_LABEL: AtomicUsize = AtomicUsize::new(0);
    static DISK_BAR: AtomicUsize = AtomicUsize::new(0);
    static DISK_LABEL: AtomicUsize = AtomicUsize::new(0);
    static GPU_BAR: AtomicUsize = AtomicUsize::new(0);
    static GPU_LABEL: AtomicUsize = AtomicUsize::new(0);
    static MON_INFO_HWND: AtomicUsize = AtomicUsize::new(0);
    static STARTUP_LIST_HWND: AtomicUsize = AtomicUsize::new(0);
    static STARTUP_DETAIL_HWND: AtomicUsize = AtomicUsize::new(0);
    static STARTUP_ITEMS: Mutex<Vec<(String, String, String, bool)>> = Mutex::new(Vec::new());
    static PROGRAMS_LIST_HWND: AtomicUsize = AtomicUsize::new(0);
    static RESIDUES_LIST_HWND: AtomicUsize = AtomicUsize::new(0);
    static PROGRAM_SEARCH_HWND: AtomicUsize = AtomicUsize::new(0);
    static PROGRAM_DETAIL_HWND: AtomicUsize = AtomicUsize::new(0);
    static PROGRAMS: Mutex<Vec<InstalledProgram>> = Mutex::new(Vec::new());
    static DISPLAYED_PROGRAMS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static RESIDUES: Mutex<Vec<Residue>> = Mutex::new(Vec::new());
    static CONTROL_RECTS: Mutex<Vec<(usize, i32, i32, i32, i32)>> = Mutex::new(Vec::new());

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    // (id do controle, ação, texto)
    const BUTTONS: &[(usize, &str, &str)] = &[
        (1001, "refresh", "Atualizar diagnóstico"),
        (1010, "modo_live", "▶ Aplicar Modo Live"),
        (1011, "reverter_live", "Reverter Modo Live"),
        (1012, "open_focus", "Abrir “Não perturbe”"),
        (1020, "clean_temp", "Limpar temporários"),
        (1021, "empty_recycle", "Esvaziar Lixeira"),
        (1022, "open_storage", "Sensor de Armazenamento"),
        (1023, "open_disk_cleanup", "Limpeza de Disco"),
        (1030, "power_high", "Energia: Alto desempenho"),
        (1031, "power_balanced", "Energia: Equilibrado"),
        (1032, "game_mode_on", "Ligar Modo de Jogo"),
        (1033, "transparency_off", "Desligar transparência"),
        (1034, "transparency_on", "Ligar transparência"),
        (1035, "visual_performance", "Efeitos visuais p/ desempenho"),
        (1036, "visual_default", "Efeitos visuais padrão"),
        (1040, "open_startup", "Apps de inicialização"),
        (1041, "open_task_manager", "Gerenciador de Tarefas"),
        (1050, "flush_dns", "Limpar cache de DNS"),
        (1051, "ping_test", "Testar ping"),
        (1060, "restore_point", "Criar ponto de restauração"),
        (1061, "sfc", "Verificar arquivos (SFC)"),
        (1062, "open_update", "Windows Update"),
        (1063, "open_defrag", "Otimizar unidades"),
        (1064, "restart_admin", "Reiniciar como administrador"),
        (900, "tab_otimizar", "Otimizar"),
        (901, "tab_sistema", "Sistema e extras"),
        (1070, "otimizacao_completa", "⚡ Otimização completa segura"),
        (1071, "dvr_off", "Desligar gravação em 2º plano"),
        (1072, "mouse_accel_off", "Desligar aceleração do mouse"),
        (1073, "hags_on", "Ligar HAGS (GPU)"),
        (1074, "widgets_off", "Desligar Widgets/Copilot"),
        (1080, "system_info", "Info completa do PC"),
        (1081, "disk_health", "Saúde do disco"),
        (1082, "top_processes", "Processos que mais pesam"),
        (1083, "list_startup", "Listar inicialização"),
        (1084, "open_device_manager", "Gerenciador de Dispositivos"),
        (1090, "dns_cloudflare", "DNS Cloudflare (1.1.1.1)"),
        (1091, "dns_auto", "DNS automático"),
        (1092, "net_diag", "Diagnóstico de rede"),
        (1093, "net_optimize", "Otimizar rede"),
        (1094, "net_driver", "Driver de rede: buscar"),
        (1095, "net_restore", "Restaurar rede"),
        (902, "tab_monitor", "Monitor"),
        (903, "tab_inicializacao", "Inicialização"),
        (1100, "health_score", "Analisar saúde do PC"),
        (1101, "benchmark", "🏁 Benchmark rápido"),
        (1102, "analyze_cleanup", "Analisar limpeza"),
        (1103, "clean_deep", "Limpeza profunda"),
        (1104, "export_report", "Exportar relatório"),
        (1110, "startup_refresh", "Atualizar lista"),
        (1111, "startup_disable", "Desativar selecionado"),
        (1112, "startup_enable", "Ativar selecionado"),
        (904, "tab_desinstalar", "Desinstalar"),
        (905, "tab_debloat", "Debloat e drivers"),
        (1120, "programs_refresh", "Atualizar lista"),
        (1121, "program_uninstall", "Desinstalar selecionado"),
        (1122, "residues_scan", "Escanear resíduos"),
        (1123, "residues_clean", "Limpar resíduos"),
        (1124, "residues_clean_all", "Limpar tudo, incl. órfãs"),
        (1125, "programs_filter", "Filtrar"),
        (1140, "programs_sort_size", "Maiores primeiro"),
        (1141, "windows_update_pause", "Pausar Windows Update"),
        (1128, "residues_ignore", "Ignorar selecionado (não é resíduo)"),
        (1130, "debloat_list", "Listar bloat instalado"),
        (1131, "debloat_remove", "Remover bloat seguro"),
        (1132, "telemetry_off", "Desligar telemetria/sugestões"),
        (1133, "drivers_check", "Ver drivers"),
        (1134, "winget_list", "Atualizações de apps"),
        (1135, "winget_upgrade_all", "Atualizar todos os apps"),
        (1136, "windows_update_scan", "Buscar Windows Update"),
        (1137, "temperatures", "🌡 Medir temperaturas"),
        (1138, "edge_remove", "Remover Microsoft Edge"),
        (1139, "net_driver", "Atualizar driver de rede"),
    ];

    unsafe fn make_font(size: i32, bold: bool) -> HFONT {
        CreateFontW(
            -size, 0, 0, 0, if bold { 700 } else { 400 }, 0, 0, 0, 1, 0, 0, 5, 0,
            wide("Segoe UI").as_ptr(),
        )
    }

    unsafe fn control(
        parent: HWND, class: &str, text: &str, style: u32,
        x: i32, y: i32, w: i32, h: i32, id: usize, font: HFONT,
    ) -> HWND {
        let hwnd = CreateWindowExW(
            0,
            wide(class).as_ptr(),
            wide(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            x, y, w, h,
            parent,
            id as *mut c_void,
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null_mut(),
        );
        if !hwnd.is_null() && !font.is_null() {
            SendMessageW(hwnd, WM_SETFONT, font as WPARAM, 1);
        }
        if !hwnd.is_null() {
            if let Ok(mut rects) = CONTROL_RECTS.lock() {
                rects.push((hwnd as usize, x, y, w, h));
            }
        }
        let page = BUILD_PAGE.load(Ordering::SeqCst);
        if page != 0 && !hwnd.is_null() {
            if let Ok(mut list) = PAGE_CONTROLS.lock() {
                list.push((page, hwnd as usize));
            }
            if page != CURRENT_TAB.load(Ordering::SeqCst) {
                ShowWindow(hwnd, 0); // SW_HIDE
            }
        }
        hwnd
    }

    unsafe fn button(parent: HWND, id: usize, text: &str, x: i32, y: i32, w: i32, font: HFONT) {
        let hwnd = control(parent, "BUTTON", text, BS_OWNERDRAW | WS_TABSTOP, x, y, w, 34, id, font);
        if let Ok(mut list) = BUTTON_HWNDS.lock() {
            list.push((id, hwnd as usize));
        }
    }

    /// Trava/destrava os botões de ação. O de atualizar diagnóstico (1001)
    /// fica sempre livre: ele não mexe em nada.
    fn set_action_buttons_enabled(enabled: bool) {
        if let Ok(list) = BUTTON_HWNDS.lock() {
            for (id, hwnd) in list.iter() {
                if *id != 1001 && !(900..=905).contains(id) {
                    unsafe { EnableWindow(*hwnd as HWND, if enabled { 1 } else { 0 }) };
                }
            }
        }
    }

    /// Trava listas e busca enquanto desinstala/escaneia: nada de trocar a
    /// seleção no meio do processo (o Fortnite selecionado durante a
    /// desinstalação do Copilot foi o sintoma).
    fn set_lists_enabled(enabled: bool) {
        for slot in [
            &PROGRAMS_LIST_HWND,
            &RESIDUES_LIST_HWND,
            &PROGRAM_SEARCH_HWND,
        ] {
            let hwnd = slot.load(Ordering::SeqCst) as HWND;
            if !hwnd.is_null() {
                unsafe { EnableWindow(hwnd, if enabled { 1 } else { 0 }) };
            }
        }
    }

    /// Texto de detalhes do programa. Tamanho zerado no registro NÃO é
    /// "0 MB": muito programa instalado não informa EstimatedSize. Nesse
    /// caso o app mede a pasta em segundo plano e mostra o valor medido.
    fn program_detail_text(prog: &InstalledProgram, measured: Option<Option<f64>>) -> String {
        let size = if prog.size_mb > 0.0 {
            if prog.size_from_folder {
                if prog.declared_size_mb > 0.0 {
                    format!(
                        "{} (medido na pasta; o Windows registrou {})",
                        format_size_mb(prog.size_mb),
                        format_size_mb(prog.declared_size_mb)
                    )
                } else {
                    format!(
                        "{} (medido na pasta; o Windows não informou)",
                        format_size_mb(prog.size_mb)
                    )
                }
            } else {
                format_size_mb(prog.size_mb)
            }
        } else {
            match measured {
                None => {
                    if prog.size_checked {
                        "não informado pelo Windows (pasta grande demais para medir rápido)"
                            .to_string()
                    } else if prog.size_location.is_empty() {
                        "não informado pelo Windows".to_string()
                    } else {
                        "não informado pelo Windows — medindo a pasta…".to_string()
                    }
                }
                Some(Some(mb)) => format!("{} (medido na pasta; o Windows não informou)", format_size_mb(mb)),
                Some(None) => "não informado pelo Windows (pasta grande demais para medir rápido)".to_string(),
            }
        };
        format!(
            "{}\nVersão: {}\nFabricante: {}\nTamanho: {}\nPasta: {}",
            prog.name,
            if prog.version.is_empty() { "não informada" } else { &prog.version },
            if prog.publisher.is_empty() { "não informado" } else { &prog.publisher },
            size,
            if !prog.install_location.is_empty() {
                &prog.install_location
            } else if !prog.size_location.is_empty() {
                &prog.size_location
            } else {
                "não informada"
            }
        )
    }

    /// Linha do programa na lista. Programa sem tamanho no registro não
    /// fica em branco nem "0 MB": mostra medindo/não informado até a
    /// medição da pasta preencher o valor real.
    fn program_list_text(prog: &InstalledProgram) -> String {
        let mut text = prog.name.clone();
        if !prog.version.is_empty() {
            text.push_str(&format!("  ·  {}", prog.version));
        }
        if prog.size_mb > 0.0 {
            text.push_str(&format!("  ·  {}", format_size_mb(prog.size_mb)));
        } else if prog.size_checked || prog.size_location.is_empty() {
            text.push_str("  ·  tamanho não informado");
        } else {
            text.push_str("  ·  medindo tamanho…");
        }
        text
    }

    fn layout_for_size(client_w: i32, client_h: i32) {
        if client_w < 100 || client_h < 100 {
            return;
        }
        let sx = client_w as f64 / 1020.0;
        let sy = client_h as f64 / 840.0;
        let main = MAIN_HWND.load(Ordering::SeqCst) as HWND;
        if let Ok(rects) = CONTROL_RECTS.lock() {
            for (hwnd, x, y, w, h) in rects.iter() {
                unsafe {
                    MoveWindow(
                        *hwnd as HWND,
                        (*x as f64 * sx).round() as i32,
                        (*y as f64 * sy).round() as i32,
                        ((*w as f64 * sx).round() as i32).max(10),
                        ((*h as f64 * sy).round() as i32).max(10),
                        1,
                    );
                }
            }
        }
        if !main.is_null() {
            unsafe {
                InvalidateRect(main, std::ptr::null(), 1);
            }
        }
    }

    fn set_page(page: usize) {
        CURRENT_TAB.store(page, Ordering::SeqCst);
        if let Ok(list) = PAGE_CONTROLS.lock() {
            for (p, hwnd) in list.iter() {
                unsafe { ShowWindow(*hwnd as HWND, if *p == page { 5 } else { 0 }) };
            }
        }
        let main = MAIN_HWND.load(Ordering::SeqCst) as HWND;
        if !main.is_null() {
            unsafe { InvalidateRect(main, std::ptr::null(), 1) };
        }
    }

    unsafe fn group(parent: HWND, text: &str, x: i32, y: i32, w: i32, h: i32, font: HFONT) {
        control(parent, "BUTTON", text, BS_GROUPBOX, x, y, w, h, 0, font);
    }

    unsafe fn build_ui(parent: HWND) {
        let title_font = make_font(28, true);
        let font = make_font(15, false);
        let small = make_font(14, false);

        control(parent, "STATIC", "Otimizador do Covil v1.6.20", 0, 20, 12, 700, 38, 0, title_font);
        control(
            parent, "STATIC",
            "Só otimização do Windows, em Rust nativo — sem navegador, sem Electron. Sem FPS milagroso, sem desativar antivírus, sem “limpar registro”: limpeza segura e ajustes reversíveis.",
            0, 20, 50, 980, 34, 0, small,
        );

        // Diagnóstico (sempre visível)
        group(parent, " Saúde deste PC ", 20, 88, 980, 112, font);
        let diag = control(parent, "STATIC", "Lendo o Windows…", 0, 36, 114, 790, 80, 0, small);
        DIAG_HWND.store(diag as usize, Ordering::SeqCst);
        button(parent, 1001, "Atualizar diagnóstico", 838, 126, 146, small);

        // Abas
        button(parent, 900, "Otimizar", 20, 208, 118, font);
        button(parent, 901, "Sistema e extras", 146, 208, 168, font);
        button(parent, 902, "Monitor", 322, 208, 118, font);
        button(parent, 903, "Inicialização", 448, 208, 158, font);
        button(parent, 904, "Desinstalar", 614, 208, 138, font);
        button(parent, 905, "Debloat e drivers", 760, 208, 178, font);

        // ---------------- Página 1: Otimizar ----------------
        BUILD_PAGE.store(1, Ordering::SeqCst);

        group(parent, " Modo Live — para jogo e live (reversível) ", 20, 252, 482, 122, font);
        button(parent, 1010, "▶ Aplicar Modo Live", 36, 280, 216, font);
        button(parent, 1011, "Reverter Modo Live", 262, 280, 216, font);
        button(parent, 1012, "Abrir “Não perturbe”", 36, 324, 216, font);
        control(parent, "STATIC", "Alto desempenho + Modo de Jogo,\ntransparência off e DNS limpo.", 0, 262, 324, 220, 40, 0, small);

        group(parent, " Limpeza segura ", 518, 252, 482, 122, font);
        button(parent, 1020, "Limpar temporários", 534, 280, 216, font);
        button(parent, 1021, "Esvaziar Lixeira", 760, 280, 216, font);
        button(parent, 1022, "Sensor de Armazenamento", 534, 324, 216, font);
        button(parent, 1023, "Limpeza de Disco", 760, 324, 216, font);

        group(parent, " Desempenho — um ajuste por vez, tudo reversível ", 20, 384, 482, 206, font);
        let perf = [
            (1030, "Energia: Alto desempenho"), (1031, "Energia: Equilibrado"),
            (1032, "Ligar Modo de Jogo"), (1033, "Desligar transparência"),
            (1034, "Ligar transparência"), (1035, "Efeitos visuais p/ desempenho"),
            (1036, "Efeitos visuais padrão"),
        ];
        for (i, (id, text)) in perf.iter().enumerate() {
            let x = if i % 2 == 0 { 36 } else { 262 };
            let y = 412 + (i as i32 / 2) * 44;
            button(parent, *id, text, x, y, 216, font);
        }

        group(parent, " Inicialização e consumo — você decide ", 518, 384, 482, 96, font);
        button(parent, 1040, "Apps de inicialização", 534, 412, 216, font);
        button(parent, 1041, "Gerenciador de Tarefas", 760, 412, 216, font);
        control(parent, "STATIC", "Desligue só o que você reconhece. Na dúvida, não desligue.", 0, 534, 452, 440, 22, 0, small);

        group(parent, " Rede ", 518, 490, 482, 100, font);
        button(parent, 1050, "Limpar cache de DNS", 534, 518, 216, font);
        button(parent, 1051, "Testar ping", 760, 518, 216, font);
        control(parent, "STATIC", "Perda de pacotes no ping = problema de conexão, não de otimização.", 0, 534, 558, 440, 22, 0, small);

        group(parent, " Manutenção oficial do Windows ", 20, 600, 980, 88, font);
        button(parent, 1060, "Criar ponto de restauração", 36, 628, 182, font);
        button(parent, 1064, "Reiniciar como admin", 228, 628, 182, font);
        button(parent, 1061, "Verificar arquivos (SFC)", 420, 628, 182, font);
        button(parent, 1062, "Windows Update", 612, 628, 182, font);
        button(parent, 1063, "Otimizar unidades", 804, 628, 182, font);

        // ---------------- Página 2: Sistema e extras ----------------
        BUILD_PAGE.store(2, Ordering::SeqCst);

        group(parent, " Otimização completa e ajustes de jogo ", 20, 252, 980, 150, font);
        control(
            parent, "STATIC",
            "Um clique no pacote seguro inteiro, ou cada ajuste separado. HAGS precisa de administrador e de reiniciar o PC.",
            0, 36, 278, 940, 22, 0, small,
        );
        button(parent, 1070, "⚡ Otimização completa segura", 36, 306, 300, font);
        button(parent, 1071, "Desligar gravação em 2º plano", 346, 306, 300, font);
        button(parent, 1072, "Desligar aceleração do mouse", 656, 306, 300, font);
        button(parent, 1073, "Ligar HAGS (GPU)", 36, 350, 300, font);
        button(parent, 1074, "Desligar Widgets/Copilot", 346, 350, 300, font);
        control(parent, "STATIC", "Gravação em 2º plano e aceleração do mouse são os dois vilões clássicos de FPS e mira.", 0, 656, 356, 300, 40, 0, small);

        group(parent, " Sistema — enxergar antes de mexer ", 20, 412, 482, 178, font);
        button(parent, 1080, "Info completa do PC", 36, 440, 216, font);
        button(parent, 1081, "Saúde do disco", 262, 440, 216, font);
        button(parent, 1082, "Processos que mais pesam", 36, 484, 216, font);
        button(parent, 1083, "Listar inicialização", 262, 484, 216, font);
        button(parent, 1084, "Gerenciador de Dispositivos", 36, 528, 216, font);
        button(parent, 1141, "Pausar Windows Update", 262, 528, 216, font);
        control(parent, "STATIC", "GPU, SSD, RAM, processos e\ndrivers — tudo no registro abaixo.", 0, 262, 528, 220, 40, 0, small);

        group(parent, " Rede avançada ", 518, 412, 482, 178, font);
        button(parent, 1090, "DNS Cloudflare (1.1.1.1)", 534, 440, 216, font);
        button(parent, 1091, "DNS automático", 760, 440, 216, font);
        button(parent, 1092, "Diagnóstico de rede", 534, 484, 216, font);
        button(parent, 1093, "Otimizar rede", 760, 484, 216, font);
        button(parent, 1094, "Driver de rede: buscar", 534, 528, 216, font);
        button(parent, 1095, "Restaurar rede", 760, 528, 216, font);

        group(parent, " Regras da casa ", 20, 600, 980, 88, font);
        control(
            parent, "STATIC",
            "Nada aqui desativa antivírus, apaga arquivo pessoal ou “limpa registro”. Ajuste que precisa de administrador ou de reiniciar avisa antes. Se algo piorar, o ponto de restauração criado na abertura traz o Windows de volta.",
            0, 36, 628, 948, 52, 0, small,
        );

        // ---------------- Página 3: Monitor ----------------
        BUILD_PAGE.store(3, Ordering::SeqCst);

        group(parent, " Monitor em tempo real ", 20, 252, 980, 196, font);
        let bars = [
            ("CPU", 282, &CPU_BAR, &CPU_LABEL),
            ("Memória RAM", 318, &RAM_BAR, &RAM_LABEL),
            ("Disco C: usado", 354, &DISK_BAR, &DISK_LABEL),
            ("GPU (placa de vídeo)", 390, &GPU_BAR, &GPU_LABEL),
        ];
        for (label, y, bar_slot, label_slot) in bars {
            control(parent, "STATIC", label, 0, 36, y + 2, 170, 22, 0, font);
            let bar = control(parent, "msctls_progress32", "", 1, 214, y, 560, 22, 0, small);
            unsafe {
                SendMessageW(bar, PBM_SETRANGE32, 0, 100);
                SendMessageW(bar, PBM_SETBARCOLOR, 0, MAGENTA as LPARAM);
                SendMessageW(bar, PBM_SETBKCOLOR, 0, DEEP as LPARAM);
            }
            bar_slot.store(bar as usize, Ordering::SeqCst);
            let value = control(parent, "STATIC", "—", 0, 790, y + 2, 190, 22, 0, font);
            label_slot.store(value as usize, Ordering::SeqCst);
        }
        let mon_info = control(parent, "STATIC", "Lendo sensores…", 0, 36, 424, 940, 22, 0, small);
        MON_INFO_HWND.store(mon_info as usize, Ordering::SeqCst);

        group(parent, " Saúde do PC ", 20, 456, 980, 140, font);
        let score_font = make_font(44, true);
        let score = control(parent, "STATIC", "—/100", 0, 36, 492, 230, 60, 0, score_font);
        SCORE_HWND.store(score as usize, Ordering::SeqCst);
        let reco = control(
            parent, "EDIT",
            "A análise roda sozinha depois da proteção. Aqui aparecem os motivos da nota, um por linha, com o desconto de cada um.",
            ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | WS_VSCROLL | WS_BORDER,
            280, 486, 700, 100, 0, small,
        );
        RECO_HWND.store(reco as usize, Ordering::SeqCst);
        button(parent, 1100, "Analisar saúde do PC", 36, 552, 220, font);

        button(parent, 1101, "🏁 Benchmark rápido", 20, 612, 232, font);
        button(parent, 1102, "Analisar limpeza", 262, 612, 232, font);
        button(parent, 1103, "Limpeza profunda", 504, 612, 232, font);
        button(parent, 1104, "Exportar relatório", 746, 612, 232, font);
        control(parent, "STATIC", "Benchmark mede CPU, memória e disco para comparar antes/depois. Relatório vai para a Área de Trabalho.", 0, 20, 654, 980, 22, 0, small);

        // ---------------- Página 4: Inicialização ----------------
        BUILD_PAGE.store(4, Ordering::SeqCst);

        group(parent, " Programas que abrem junto com o Windows ", 20, 252, 980, 436, font);
        control(
            parent, "STATIC",
            "Selecione e desative o que não precisa abrir junto. Nada é apagado: dá para reativar aqui mesmo. Clique duplo alterna.",
            0, 36, 278, 940, 22, 0, small,
        );
        let list = control(
            parent, "LISTBOX", "",
            LBS_NOTIFY | WS_VSCROLL | WS_BORDER,
            36, 306, 640, 356, 1115, small,
        );
        STARTUP_LIST_HWND.store(list as usize, Ordering::SeqCst);
        button(parent, 1110, "Atualizar lista", 692, 306, 268, font);
        button(parent, 1111, "Desativar selecionado", 692, 350, 268, font);
        button(parent, 1112, "Ativar selecionado", 692, 394, 268, font);
        let detail = control(
            parent, "STATIC",
            "Carregando a lista…\n\nDica: antivírus, driver de vídeo/áudio e o que você usa todo dia ficam ligados. Launcher de jogo, atualizador e “helper” geralmente podem esperar você abrir na mão.",
            0, 692, 448, 268, 200, 0, small,
        );
        STARTUP_DETAIL_HWND.store(detail as usize, Ordering::SeqCst);

        // ---------------- Página 5: Desinstalar sem resíduo ----------------
        BUILD_PAGE.store(5, Ordering::SeqCst);

        group(parent, " Desinstalar sem deixar resíduo ", 20, 252, 980, 436, font);
        control(parent, "STATIC", "Programas instalados:", 0, 36, 278, 300, 22, 0, font);
        let search = control(parent, "EDIT", "", WS_BORDER, 344, 276, 180, 26, 0, small);
        PROGRAM_SEARCH_HWND.store(search as usize, Ordering::SeqCst);
        button(parent, 1125, "Filtrar", 532, 274, 64, small);
        button(parent, 1140, "Maiores primeiro", 604, 274, 372, small);
        let programs = control(
            parent, "LISTBOX", "",
            LBS_NOTIFY | WS_VSCROLL | WS_BORDER,
            36, 306, 560, 196, 1126, small,
        );
        PROGRAMS_LIST_HWND.store(programs as usize, Ordering::SeqCst);
        button(parent, 1120, "Atualizar lista", 612, 306, 364, font);
        button(parent, 1121, "Desinstalar selecionado", 612, 350, 364, font);
        let prog_detail = control(
            parent, "STATIC",
            "Selecione um programa. Ao desinstalar por aqui, o app roda o desinstalador oficial, espera terminar e já procura pasta, registro, atalho e inicialização que sobraram.",
            0, 612, 394, 364, 108, 0, small,
        );
        PROGRAM_DETAIL_HWND.store(prog_detail as usize, Ordering::SeqCst);

        control(parent, "STATIC", "Resíduos encontrados:", 0, 36, 510, 400, 22, 0, font);
        let residues = control(
            parent, "LISTBOX", "",
            LBS_NOTIFY | WS_VSCROLL | WS_HSCROLL | WS_BORDER,
            36, 536, 560, 136, 1127, small,
        );
        RESIDUES_LIST_HWND.store(residues as usize, Ordering::SeqCst);
        button(parent, 1122, "Escanear resíduos", 612, 536, 364, font);
        button(parent, 1123, "Limpar resíduos", 612, 574, 176, font);
        button(parent, 1124, "Limpar tudo, incl. órfãs", 796, 574, 180, font);
        button(parent, 1128, "Ignorar selecionado (não é resíduo)", 612, 612, 364, font);
        control(
            parent, "STATIC",
            "Clique num resíduo para ver o caminho inteiro. Órfã possível só sai no “Limpar tudo”, depois de conferir.",
            0, 612, 650, 364, 36, 0, small,
        );

        // ---------------- Página 6: Debloat e drivers ----------------
        BUILD_PAGE.store(6, Ordering::SeqCst);

        group(parent, " Debloat — tirar o que veio de fábrica e ninguém pediu ", 20, 252, 980, 150, font);
        button(parent, 1130, "Listar bloat instalado", 36, 286, 232, font);
        button(parent, 1131, "Remover bloat seguro", 278, 286, 232, font);
        button(parent, 1132, "Telemetria/sugestões off", 520, 286, 232, font);
        button(parent, 1138, "Remover Microsoft Edge", 762, 286, 202, font);
        control(
            parent, "STATIC",
            "Lista segura: Notícias, Clima, Clipchamp, Teams pessoal, Copilot, Cortana, Widgets, Solitaire e joguinhos de fábrica. Xbox, Game Bar, Loja, Spotify, Terminal, Fotos e Calculadora ficam. Edge é botão separado, com confirmação própria, e o WebView2 fica. Tudo pode voltar pela Microsoft Store.",
            0, 36, 330, 940, 52, 0, small,
        );

        group(parent, " Drivers e atualizações ", 20, 412, 620, 178, font);
        button(parent, 1133, "Ver drivers", 36, 446, 286, font);
        button(parent, 1136, "Buscar Windows Update", 332, 446, 286, font);
        button(parent, 1134, "Atualizações de apps", 36, 490, 286, font);
        button(parent, 1135, "Atualizar todos os apps", 332, 490, 286, font);
        button(parent, 1139, "Atualizar driver de rede", 36, 534, 286, font);
        control(
            parent, "STATIC",
            "Driver de rede: busca oficial automática pela sua placa. GPU: site da AMD/NVIDIA/Intel. Apps: winget da Microsoft.",
            0, 332, 534, 286, 44, 0, small,
        );

        group(parent, " Temperaturas ", 656, 412, 344, 178, font);
        button(parent, 1137, "🌡 Medir temperaturas", 672, 446, 312, font);
        control(
            parent, "STATIC",
            "Mede o que o Windows expõe: zona térmica, GPU NVIDIA via nvidia-smi, uso de GPU e temperatura de disco. Sensor que o Windows não expõe, o app diz que não expõe — sem inventar número.",
            0, 672, 490, 312, 88, 0, small,
        );

        BUILD_PAGE.store(0, Ordering::SeqCst);

        // Registro (sempre visível)
        control(parent, "STATIC", "Registro do que foi feito:", 0, 20, 700, 400, 22, 0, font);
        let log = control(
            parent, "EDIT",
            "🛡 Criando/verificando o ponto de restauração de proteção… os botões ficam travados até terminar, para ninguém clicar em tudo sem proteção.",
            ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | WS_VSCROLL | WS_BORDER,
            20, 724, 980, 96, 0, small,
        );
        LOG_HWND.store(log as usize, Ordering::SeqCst);
        if let Ok(mut t) = LOG_TEXT.lock() {
            *t = "🛡 Criando/verificando o ponto de restauração de proteção… os botões ficam travados até terminar, para ninguém clicar em tudo sem proteção.".into();
        }
    }

    fn append_log(line: &str) {
        let hwnd = LOG_HWND.load(Ordering::SeqCst) as HWND;
        let first = {
            let mut guard = match LOG_TEXT.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            let first = guard.starts_with("🛡 Criando");
            if first {
                guard.clear();
            }
            if !guard.is_empty() {
                guard.push('\n');
            }
            guard.push_str(line);
            first
        };
        if hwnd.is_null() {
            return;
        }
        let normalized = line.replace("\r\n", "\n").replace('\n', "\r\n");
        unsafe {
            if first {
                SetWindowTextW(hwnd, wide(&normalized).as_ptr());
            } else {
                let len = GetWindowTextLengthW(hwnd).max(0) as usize;
                SendMessageW(hwnd, EM_SETSEL, len, len as LPARAM);
                let chunk = format!("\r\n{normalized}");
                SendMessageW(hwnd, EM_REPLACESEL, 0, wide(&chunk).as_ptr() as LPARAM);
            }
            let len = GetWindowTextLengthW(hwnd).max(0) as usize;
            SendMessageW(hwnd, EM_SETSEL, len, len as LPARAM);
            SendMessageW(hwnd, EM_SCROLLCARET, 0, 0);
            // Repaint completo: sem isso sobra "fantasma" da linha anterior
            // sobreposta no registro (visto nos prints).
            InvalidateRect(hwnd, std::ptr::null(), 1);
            UpdateWindow(hwnd);
        }
    }

    fn refresh_diagnostic() {
        let main = MAIN_HWND.load(Ordering::SeqCst);
        std::thread::spawn(move || {
            let text = diagnostic();
            let boxed = Box::into_raw(Box::new(text)) as LPARAM;
            unsafe {
                PostMessageW(main as HWND, WM_APP_DIAG, 0, boxed);
            }
        });
    }

    fn start_auto_protection() {
        let main = MAIN_HWND.load(Ordering::SeqCst);
        std::thread::spawn(move || {
            let (status, message) = auto_restore_point();
            let payload = format!("{status}|{message}");
            let boxed = Box::into_raw(Box::new(payload)) as LPARAM;
            unsafe {
                PostMessageW(main as HWND, WM_APP_PROTECTION, 0, boxed);
            }
        });
    }

    fn ft_to_u64(ft: FileTime) -> u64 {
        ((ft.high as u64) << 32) | ft.low as u64
    }

    /// Uso da GPU e VRAM pelos contadores oficiais do Windows (PDH),
    /// os mesmos do Gerenciador de Tarefas. Sem processo externo.
    struct GpuSampler {
        query: *mut c_void,
        engine: *mut c_void,
        memory: *mut c_void,
        vram_total_gb: f64,
    }
    impl GpuSampler {
        fn new() -> Option<Self> {
            unsafe {
                let mut query: *mut c_void = std::ptr::null_mut();
                if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
                    return None;
                }
                let mut engine: *mut c_void = std::ptr::null_mut();
                let mut memory: *mut c_void = std::ptr::null_mut();
                let ok_engine = PdhAddEnglishCounterW(
                    query,
                    wide("\\GPU Engine(*)\\Utilization Percentage").as_ptr(),
                    0,
                    &mut engine,
                ) == 0;
                let ok_memory = PdhAddEnglishCounterW(
                    query,
                    wide("\\GPU Adapter Memory(*)\\Dedicated Usage").as_ptr(),
                    0,
                    &mut memory,
                ) == 0;
                if !ok_engine && !ok_memory {
                    return None;
                }
                PdhCollectQueryData(query);
                // VRAM total do registro do driver (uma vez só).
                let vram_total_gb = run_ps(
                    "$ErrorActionPreference='SilentlyContinue'; $k='HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}'; (Get-ChildItem $k | ForEach-Object { (Get-ItemProperty $_.PSPath).'HardwareInformation.qwMemorySize' } | Measure-Object -Maximum).Maximum / 1GB",
                )
                .ok()
                .and_then(|out| out.trim().replace(',', ".").parse::<f64>().ok())
                .unwrap_or(0.0);
                Some(Self { query, engine, memory, vram_total_gb })
            }
        }
        fn counter_items(&self, counter: *mut c_void) -> Vec<(String, f64)> {
            if counter.is_null() {
                return Vec::new();
            }
            unsafe {
                let mut size: u32 = 0;
                let mut count: u32 = 0;
                PdhGetFormattedCounterArrayW(
                    counter, 0x0000_0200, &mut size, &mut count, std::ptr::null_mut(),
                );
                if size == 0 {
                    return Vec::new();
                }
                let mut buffer = vec![0u8; size as usize];
                if PdhGetFormattedCounterArrayW(
                    counter,
                    0x0000_0200,
                    &mut size,
                    &mut count,
                    buffer.as_mut_ptr() as *mut c_void,
                ) != 0
                {
                    return Vec::new();
                }
                let items = buffer.as_ptr() as *const PdhFmtCounterValueItem;
                let mut result = Vec::new();
                for i in 0..count as usize {
                    let item = &*items.add(i);
                    if item.value.status != 0 || item.name.is_null() {
                        continue;
                    }
                    let mut len = 0usize;
                    while *item.name.add(len) != 0 {
                        len += 1;
                    }
                    let name =
                        String::from_utf16_lossy(std::slice::from_raw_parts(item.name, len));
                    result.push((name, item.value.double_value));
                }
                result
            }
        }
        /// (uso 3D %, VRAM usada GB) — -1 quando o Windows não expõe.
        fn sample(&self) -> (f64, f64) {
            unsafe {
                PdhCollectQueryData(self.query);
            }
            let engine_items = self.counter_items(self.engine);
            let gpu_pct = if engine_items.is_empty() {
                -1.0
            } else {
                engine_items
                    .iter()
                    .filter(|(name, _)| name.to_lowercase().contains("engtype_3d"))
                    .map(|(_, value)| *value)
                    .sum::<f64>()
                    .min(100.0)
            };
            let memory_items = self.counter_items(self.memory);
            let vram_used = if memory_items.is_empty() {
                -1.0
            } else {
                memory_items
                    .iter()
                    .map(|(_, value)| *value)
                    .fold(0.0f64, f64::max)
                    / 1_073_741_824.0
            };
            (gpu_pct, vram_used)
        }
    }

    fn start_monitor() {
        let main = MAIN_HWND.load(Ordering::SeqCst);
        std::thread::spawn(move || {
            let gpu_sampler = GpuSampler::new();
            let (mut prev_idle, mut prev_total) = (0u64, 0u64);
            loop {
                let payload = unsafe {
                    let (mut idle, mut kernel, mut user) =
                        (FileTime::default(), FileTime::default(), FileTime::default());
                    GetSystemTimes(&mut idle, &mut kernel, &mut user);
                    let idle_now = ft_to_u64(idle);
                    let total_now = ft_to_u64(kernel) + ft_to_u64(user);
                    let cpu = if prev_total > 0 && total_now > prev_total {
                        let busy = (total_now - prev_total).saturating_sub(idle_now - prev_idle);
                        (busy as f64 / (total_now - prev_total) as f64 * 100.0).round() as i64
                    } else {
                        0
                    };
                    prev_idle = idle_now;
                    prev_total = total_now;

                    let mut mem = MemoryStatusEx {
                        length: std::mem::size_of::<MemoryStatusEx>() as u32,
                        ..Default::default()
                    };
                    GlobalMemoryStatusEx(&mut mem);
                    let ram_free_gb = mem.avail_phys as f64 / 1_073_741_824.0;
                    let ram_total_gb = mem.total_phys as f64 / 1_073_741_824.0;

                    let (mut free_avail, mut total, mut total_free) = (0u64, 0u64, 0u64);
                    GetDiskFreeSpaceExW(
                        wide("C:\\").as_ptr(),
                        &mut free_avail,
                        &mut total,
                        &mut total_free,
                    );
                    let disk_used_pct = if total > 0 {
                        ((total - total_free) as f64 / total as f64 * 100.0).round() as i64
                    } else {
                        0
                    };
                    let disk_free_gb = total_free as f64 / 1_073_741_824.0;
                    let uptime_h = GetTickCount64() as f64 / 3_600_000.0;

                    let mut procs = 0i64;
                    let snap = CreateToolhelp32Snapshot(0x0000_0002, 0); // TH32CS_SNAPPROCESS
                    if !snap.is_null() && snap as isize != -1 {
                        let mut entry: ProcessEntry32W = std::mem::zeroed();
                        entry.size = std::mem::size_of::<ProcessEntry32W>() as u32;
                        if Process32FirstW(snap, &mut entry) != 0 {
                            procs += 1;
                            while Process32NextW(snap, &mut entry) != 0 {
                                procs += 1;
                            }
                        }
                        CloseHandle(snap);
                    }
                    let (gpu_pct, vram_used_gb, vram_total_gb) = match &gpu_sampler {
                        Some(sampler) => {
                            let (pct, used) = sampler.sample();
                            (pct, used, sampler.vram_total_gb)
                        }
                        None => (-1.0, -1.0, 0.0),
                    };
                    format!(
                        "{}|{}|{:.1}|{:.0}|{}|{:.0}|{:.1}|{}|{:.0}|{:.1}|{:.0}",
                        cpu.clamp(0, 100),
                        mem.memory_load,
                        ram_free_gb,
                        ram_total_gb,
                        disk_used_pct.clamp(0, 100),
                        disk_free_gb,
                        uptime_h,
                        procs,
                        gpu_pct,
                        vram_used_gb,
                        vram_total_gb
                    )
                };
                let boxed = Box::into_raw(Box::new(payload)) as LPARAM;
                unsafe {
                    PostMessageW(main as HWND, WM_APP_MONITOR, 0, boxed);
                }
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        });
    }

    fn load_startup_list() {
        let main = MAIN_HWND.load(Ordering::SeqCst);
        std::thread::spawn(move || {
            let items = startup_items();
            let boxed = Box::into_raw(Box::new(items)) as LPARAM;
            unsafe {
                PostMessageW(main as HWND, WM_APP_STARTUP, 0, boxed);
            }
        });
    }

    fn load_programs() {
        let main = MAIN_HWND.load(Ordering::SeqCst);
        std::thread::spawn(move || {
            let programs = installed_programs();
            // Todo programa com pasta é medido em segundo plano, um a um:
            // quem veio zerado (Steam/Epic) ganha tamanho, e quem veio com
            // tamanho declarado estranho (1 MB para ferramenta bem maior)
            // é corrigido pelo tamanho real da pasta. A lista vai se
            // atualizando sem travar a tela. Resultado fica em cache.
            let to_measure: Vec<(String, String)> = programs
                .iter()
                .filter(|prog| {
                    !prog.size_checked && !prog.size_location.is_empty()
                })
                .map(|prog| (prog.name.clone(), prog.size_location.clone()))
                .collect();
            let boxed = Box::into_raw(Box::new(programs)) as LPARAM;
            unsafe {
                PostMessageW(main as HWND, WM_APP_PROGRAMS, 0, boxed);
            }
            for (name, location) in to_measure {
                let measured =
                    folder_size_mb_capped(&PathBuf::from(&location), 60000);
                save_measured_size(&name, &location, measured);
                let boxed =
                    Box::into_raw(Box::new((name, location, measured))) as LPARAM;
                unsafe {
                    PostMessageW(main as HWND, WM_APP_PROGRAM_SIZE, 0, boxed);
                }
            }
        });
    }

    fn fill_programs_list(filter: &str) {
        let list = PROGRAMS_LIST_HWND.load(Ordering::SeqCst) as HWND;
        if list.is_null() {
            return;
        }
        let filter = filter.to_lowercase();
        unsafe {
            SendMessageW(list, LB_RESETCONTENT, 0, 0);
        }
        let mut displayed: Vec<usize> = Vec::new();
        if let Ok(programs) = PROGRAMS.lock() {
            let mut ordem: Vec<usize> = (0..programs.len()).collect();
            if SORT_BY_SIZE.load(Ordering::SeqCst) {
                ordem.sort_by(|a, b| {
                    programs[*b]
                        .size_mb
                        .partial_cmp(&programs[*a].size_mb)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            }
            for i in ordem {
                let prog = &programs[i];
                if !filter.is_empty()
                    && !prog.name.to_lowercase().contains(&filter)
                    && !prog.publisher.to_lowercase().contains(&filter)
                {
                    continue;
                }
                displayed.push(i);
                let text = program_list_text(prog);
                unsafe {
                    SendMessageW(list, LB_ADDSTRING, 0, wide(&text).as_ptr() as LPARAM);
                }
            }
        }
        if let Ok(mut stored) = DISPLAYED_PROGRAMS.lock() {
            *stored = displayed;
        }
    }

    fn selected_program() -> Option<InstalledProgram> {
        let list = PROGRAMS_LIST_HWND.load(Ordering::SeqCst) as HWND;
        let sel = unsafe { SendMessageW(list, LB_GETCURSEL, 0, 0) };
        if sel < 0 {
            return None;
        }
        let index = DISPLAYED_PROGRAMS
            .lock()
            .ok()
            .and_then(|d| d.get(sel as usize).copied())?;
        PROGRAMS.lock().ok().and_then(|p| p.get(index).cloned())
    }

    fn fill_residues_list() {
        let list = RESIDUES_LIST_HWND.load(Ordering::SeqCst) as HWND;
        if list.is_null() {
            return;
        }
        unsafe {
            SendMessageW(list, LB_RESETCONTENT, 0, 0);
        }
        if let Ok(residues) = RESIDUES.lock() {
            if residues.is_empty() {
                unsafe {
                    SendMessageW(
                        list,
                        LB_ADDSTRING,
                        0,
                        wide("Nenhum resíduo na lista. Desinstale algo por aqui ou escaneie.").as_ptr()
                            as LPARAM,
                    );
                }
            }
            let mut widest = 0usize;
            for (_, label, _) in residues.iter() {
                widest = widest.max(label.chars().count());
                unsafe {
                    SendMessageW(list, LB_ADDSTRING, 0, wide(label).as_ptr() as LPARAM);
                }
            }
            // Barra horizontal: caminho inteiro alcançável, nunca cortado
            // bem no nome do programa.
            unsafe {
                SendMessageW(list, LB_SETHORIZONTALEXTENT, widest * 7 + 24, 0);
            }
        }
    }

    fn run_action_async(action: &'static str) {
        let friendly = BUTTONS
            .iter()
            .find(|(_, id, _)| *id == action)
            .map(|(_, _, label)| *label)
            .unwrap_or(action);
        let needs_admin = action_needs_admin(action) && !is_admin();
        if needs_admin {
            append_log(&format!(
                "… {friendly} precisa de administrador — pedindo o UAC para fazer de verdade"
            ));
        } else {
            append_log(&format!("… {friendly}"));
        }
        let main = MAIN_HWND.load(Ordering::SeqCst);
        std::thread::spawn(move || {
            let result = if needs_admin {
                run_elevated_action(action)
            } else {
                do_action(action)
            };
            let boxed = Box::into_raw(Box::new(result)) as LPARAM;
            unsafe {
                PostMessageW(main as HWND, WM_APP_LOG, 0, boxed);
            }
        });
    }

    extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                WM_CREATE => {
                    MAIN_HWND.store(hwnd as usize, Ordering::SeqCst);
                    build_ui(hwnd);
                    // Proteção primeiro: botões travados até o ponto de
                    // restauração automático ser criado/verificado.
                    set_action_buttons_enabled(false);
                    refresh_diagnostic();
                    start_auto_protection();
                    start_monitor();
                    load_startup_list();
                    load_programs();
                    0
                }
                WM_SIZE => {
                    let client_w = (l & 0xFFFF) as i32;
                    let client_h = ((l >> 16) & 0xFFFF) as i32;
                    layout_for_size(client_w, client_h);
                    0
                }
                WM_GETMINMAXINFO => {
                    let info = &mut *(l as *mut MinMaxInfo);
                    info.min_track_size = Point { x: 920, y: 780 };
                    0
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    0
                }
                WM_COMMAND => {
                    let id = w & 0xFFFF;
                    if id == 1126 {
                        if let Some(prog) = selected_program() {
                            let detail = PROGRAM_DETAIL_HWND.load(Ordering::SeqCst) as HWND;
                            if !detail.is_null() {
                                let text = program_detail_text(&prog, None);
                                SetWindowTextW(detail, wide(&text.replace('\n', "\r\n")).as_ptr());
                            }
                            if !prog.size_checked
                                && !prog.size_location.is_empty()
                            {
                                // Windows não informou o tamanho: mede a
                                // pasta em segundo plano, sem travar a tela.
                                let main = MAIN_HWND.load(Ordering::SeqCst);
                                let name = prog.name.clone();
                                let location = prog.size_location.clone();
                                std::thread::spawn(move || {
                                    let measured = folder_size_mb_capped(
                                        &PathBuf::from(&location),
                                        60000,
                                    );
                                    save_measured_size(&name, &location, measured);
                                    let boxed = Box::into_raw(Box::new((
                                        name, location, measured,
                                    ))) as LPARAM;
                                    PostMessageW(main as HWND, WM_APP_PROGRAM_SIZE, 0, boxed);
                                });
                            }
                        }
                        return 0;
                    }
                    if id == 1127 {
                        let list = RESIDUES_LIST_HWND.load(Ordering::SeqCst) as HWND;
                        let sel = SendMessageW(list, LB_GETCURSEL, 0, 0);
                        if sel >= 0 {
                            if let Some((kind, label, target)) = RESIDUES
                                .lock()
                                .ok()
                                .and_then(|r| r.get(sel as usize).cloned())
                            {
                                let detail = PROGRAM_DETAIL_HWND.load(Ordering::SeqCst) as HWND;
                                if !detail.is_null() {
                                    let text = format!(
                                        "Resíduo selecionado ({kind}):\n{label}\nAlvo: {target}"
                                    );
                                    SetWindowTextW(
                                        detail,
                                        wide(&text.replace('\n', "\r\n")).as_ptr(),
                                    );
                                }
                            }
                        }
                        return 0;
                    }
                    if id == 1115 {
                        // LBN_SELCHANGE=1 mostra detalhe; LBN_DBLCLK=2 alterna
                        let notify = (w >> 16) & 0xFFFF;
                        let list = STARTUP_LIST_HWND.load(Ordering::SeqCst) as HWND;
                        let sel = SendMessageW(list, LB_GETCURSEL, 0, 0);
                        let item = STARTUP_ITEMS
                            .lock()
                            .ok()
                            .and_then(|items| items.get(sel as usize).cloned());
                        if let Some((name, location, command, enabled)) = item {
                            let detail = STARTUP_DETAIL_HWND.load(Ordering::SeqCst) as HWND;
                            if !detail.is_null() {
                                let text = format!(
                                    "{name}\nEstado: {}\nLocal: {location}\nComando: {command}",
                                    if enabled { "LIGADO" } else { "DESLIGADO" }
                                );
                                SetWindowTextW(detail, wide(&text.replace('\n', "\r\n")).as_ptr());
                            }
                            if notify == 2 {
                                append_log(&toggle_startup(&name, &location, !enabled));
                                load_startup_list();
                            }
                        }
                        return 0;
                    }
                    if let Some((_, action, _)) = BUTTONS.iter().find(|(bid, _, _)| *bid == id) {
                        if *action == "tab_otimizar" {
                            set_page(1);
                        } else if *action == "tab_sistema" {
                            set_page(2);
                        } else if *action == "tab_monitor" {
                            set_page(3);
                        } else if *action == "tab_inicializacao" {
                            set_page(4);
                        } else if *action == "tab_desinstalar" {
                            set_page(5);
                        } else if *action == "tab_debloat" {
                            set_page(6);
                        } else if *action == "programs_refresh" {
                            append_log("… atualizando lista de programas instalados");
                            load_programs();
                        } else if *action == "programs_filter" {
                            let search = PROGRAM_SEARCH_HWND.load(Ordering::SeqCst) as HWND;
                            let mut buf = [0u16; 128];
                            let len = GetWindowTextW(search, buf.as_mut_ptr(), 128);
                            let filter = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
                            fill_programs_list(&filter);
                        } else if *action == "programs_sort_size" {
                            let novo = !SORT_BY_SIZE.load(Ordering::SeqCst);
                            SORT_BY_SIZE.store(novo, Ordering::SeqCst);
                            append_log(if novo {
                                "… programas ordenados do maior para o menor (Steam/Ubisoft contam a biblioteca inteira, jogo dentro dela aparece de novo na lista)"
                            } else {
                                "… programas em ordem alfabética"
                            });
                            fill_programs_list("");
                        } else if *action == "program_uninstall" {
                            match selected_program() {
                                Some(prog) => {
                                    let question = format!(
                                        "Desinstalar “{}” {} por aqui?\n\nRoda o desinstalador oficial, espera terminar e procura o resíduo que sobrar (pasta, registro, atalho, inicialização) para você limpar sem deixar rastro.\n\nO ponto de restauração da abertura protege o Windows, mas dado do programa apagado pelo desinstalador não volta.",
                                        prog.name, prog.version
                                    );
                                    let answer = MessageBoxW(
                                        hwnd,
                                        wide(&question).as_ptr(),
                                        wide("Otimizador do Covil").as_ptr(),
                                        MB_YESNO | MB_ICONWARNING,
                                    );
                                    if answer == IDYES {
                                        append_log(&format!(
                                            "… desinstalando “{}” — sem janela preta; se abrir o assistente do programa, conclua nele",
                                            prog.name
                                        ));
                                        set_action_buttons_enabled(false);
                                        set_lists_enabled(false);
                                        let main = MAIN_HWND.load(Ordering::SeqCst);
                                        std::thread::spawn(move || {
                                            let progress = |line: String| {
                                                let boxed =
                                                    Box::into_raw(Box::new(line)) as LPARAM;
                                                PostMessageW(
                                                    main as HWND,
                                                    WM_APP_LOG,
                                                    0,
                                                    boxed,
                                                );
                                            };
                                            let (message, residues) =
                                                uninstall_program(&prog, &progress);
                                            let boxed = Box::into_raw(Box::new((message, residues)))
                                                as LPARAM;
                                            PostMessageW(
                                                main as HWND,
                                                WM_APP_UNINSTALL_DONE,
                                                0,
                                                boxed,
                                            );
                                        });
                                    } else {
                                        append_log("Desinstalação cancelada. Nada foi feito.");
                                    }
                                }
                                None => append_log("Selecione um programa da lista primeiro."),
                            }
                        } else if *action == "residues_scan" {
                            append_log("… escaneando resíduos de desinstalações antigas (entradas quebradas, atalhos, inicialização e pastas órfãs) — programa instalado não entra como órfã");
                            set_action_buttons_enabled(false);
                            set_lists_enabled(false);
                            let main = MAIN_HWND.load(Ordering::SeqCst);
                            std::thread::spawn(move || {
                                let residues = scan_general_residues();
                                let boxed = Box::into_raw(Box::new(residues)) as LPARAM;
                                PostMessageW(main as HWND, WM_APP_RESIDUES, 0, boxed);
                            });
                        } else if *action == "residues_ignore" {
                            let list = RESIDUES_LIST_HWND.load(Ordering::SeqCst) as HWND;
                            let sel = SendMessageW(list, LB_GETCURSEL, 0, 0);
                            let item = if sel >= 0 {
                                RESIDUES
                                    .lock()
                                    .ok()
                                    .and_then(|r| r.get(sel as usize).cloned())
                            } else {
                                None
                            };
                            match item {
                                Some((kind, _, target)) if kind == "orfa" => {
                                    append_log(&ignore_residue_path(&target));
                                    if let Ok(mut stored) = RESIDUES.lock() {
                                        stored.retain(|(_, _, t)| t != &target);
                                    }
                                    fill_residues_list();
                                }
                                Some(_) => append_log(
                                    "Só pasta órfã possível pode ser ignorada; resíduo comprovado sai no “Limpar resíduos”.",
                                ),
                                None => append_log(
                                    "Selecione a pasta órfã na lista de resíduos primeiro.",
                                ),
                            }
                        } else if *action == "residues_clean" || *action == "residues_clean_all" {
                            let include_orphans = *action == "residues_clean_all";
                            let residues = RESIDUES
                                .lock()
                                .map(|r| r.clone())
                                .unwrap_or_default();
                            if residues.is_empty() {
                                append_log("Nenhum resíduo na lista. Escaneie ou desinstale algo por aqui primeiro.");
                            } else {
                                let orphans: Vec<&Residue> = residues
                                    .iter()
                                    .filter(|(kind, _, _)| kind == "orfa")
                                    .collect();
                                let proven = residues.len() - orphans.len();
                                let mut question = format!(
                                    "Apagar {proven} resíduo(s) comprovado(s){}?\n\nConfira a lista antes: pasta de programa desinstalado pode guardar configuração/save que você queira manter.",
                                    if include_orphans && !orphans.is_empty() {
                                        format!(" e {} pasta(s) órfã(s) possível(is)", orphans.len())
                                    } else if !orphans.is_empty() {
                                        " (as pastas órfãs possíveis ficam)".to_string()
                                    } else {
                                        String::new()
                                    }
                                );
                                if include_orphans && !orphans.is_empty() {
                                    question.push_str(
                                        "\n\nPastas órfãs que serão apagadas (confira nome por nome — se alguma for de programa que você ainda usa, cancele e use “Ignorar selecionado”):",
                                    );
                                    for (_, _, target) in orphans.iter().take(12) {
                                        question.push_str(&format!("\n• {target}"));
                                    }
                                    if orphans.len() > 12 {
                                        question.push_str(&format!(
                                            "\n• … e mais {}",
                                            orphans.len() - 12
                                        ));
                                    }
                                }
                                let answer = MessageBoxW(
                                    hwnd,
                                    wide(&question).as_ptr(),
                                    wide("Otimizador do Covil").as_ptr(),
                                    MB_YESNO | MB_ICONWARNING,
                                );
                                if answer == IDYES {
                                    let needs_admin = residues.iter().any(|(kind, _, target)| {
                                        residue_needs_admin(kind, target)
                                    });
                                    if needs_admin && !is_admin() {
                                        append_log("Parte desses resíduos fica em área do sistema (registro HKLM, Program Files/ProgramData). Pedindo administrador (UAC) para limpar de verdade…");
                                        set_action_buttons_enabled(false);
                                        let main = MAIN_HWND.load(Ordering::SeqCst);
                                        std::thread::spawn(move || {
                                            let (message, remaining) =
                                                match run_elevated_residue_clean(
                                                    &residues,
                                                    include_orphans,
                                                ) {
                                                    Ok(result) => result,
                                                    Err(e) => (e, residues),
                                                };
                                            let boxed = Box::into_raw(Box::new((
                                                message, remaining,
                                            )))
                                                as LPARAM;
                                            PostMessageW(
                                                main as HWND,
                                                WM_APP_UNINSTALL_DONE,
                                                0,
                                                boxed,
                                            );
                                        });
                                    } else {
                                        let (message, remaining) =
                                            clean_residues(&residues, include_orphans);
                                        append_log(&message);
                                        if let Ok(mut stored) = RESIDUES.lock() {
                                            *stored = remaining;
                                        }
                                        fill_residues_list();
                                        load_programs();
                                    }
                                } else {
                                    append_log("Limpeza de resíduos cancelada. Nada foi apagado.");
                                }
                            }
                        } else if *action == "startup_refresh" {
                            append_log("… atualizando lista de inicialização");
                            load_startup_list();
                        } else if *action == "startup_disable" || *action == "startup_enable" {
                            let list = STARTUP_LIST_HWND.load(Ordering::SeqCst) as HWND;
                            let sel = SendMessageW(list, LB_GETCURSEL, 0, 0);
                            let item = STARTUP_ITEMS
                                .lock()
                                .ok()
                                .and_then(|items| items.get(sel as usize).cloned());
                            match item {
                                Some((name, location, _, _)) => {
                                    append_log(&toggle_startup(
                                        &name,
                                        &location,
                                        *action == "startup_enable",
                                    ));
                                    load_startup_list();
                                }
                                None => append_log("Selecione um programa da lista primeiro."),
                            }
                        } else if *action == "refresh" {
                            let diag = DIAG_HWND.load(Ordering::SeqCst) as HWND;
                            if !diag.is_null() {
                                SetWindowTextW(diag, wide("Lendo o Windows…").as_ptr());
                            }
                            refresh_diagnostic();
                        } else if *action == "restart_admin" {
                            // Síncrono: espera o UAC; se abrir elevado, fecha esta janela.
                            append_log("… pedindo administrador para reabrir protegido");
                            let result = do_action(action);
                            let opened = result.starts_with('✓');
                            append_log(&result);
                            if opened {
                                PostQuitMessage(0);
                            }
                        } else {
                            // Sem proteção, ação que mexe no sistema exige
                            // confirmação extra, junto da confirmação normal.
                            let mut question: Option<String> = confirm_text(action).map(|t| t.to_string());
                            if is_modifying(action)
                                && PROTECTION_DONE.load(Ordering::SeqCst)
                                && !PROTECTED.load(Ordering::SeqCst)
                            {
                                let warn = "⚠ Você está SEM ponto de restauração de proteção.\nO ideal é “Reiniciar como administrador” (em Manutenção) antes de mexer.\nContinuar mesmo assim?";
                                question = Some(match question {
                                    Some(q) => format!("{warn}\n\n{q}"),
                                    None => warn.to_string(),
                                });
                            }
                            match question {
                                Some(text) => {
                                    let answer = MessageBoxW(
                                        hwnd,
                                        wide(&text).as_ptr(),
                                        wide("Otimizador do Covil").as_ptr(),
                                        MB_YESNO | MB_ICONWARNING,
                                    );
                                    if answer == IDYES {
                                        run_action_async(action);
                                    } else {
                                        append_log("Cancelado por você. Nada foi feito.");
                                    }
                                }
                                None => run_action_async(action),
                            }
                        }
                    }
                    0
                }
                WM_APP_LOG => {
                    let text = Box::from_raw(l as *mut String);
                    if let Some(rest) = text.strip_prefix("SCORE|") {
                        let mut lines = rest.lines();
                        let score = lines.next().unwrap_or("—").trim().to_string();
                        let reco: Vec<&str> = lines.collect();
                        let score_hwnd = SCORE_HWND.load(Ordering::SeqCst) as HWND;
                        if !score_hwnd.is_null() {
                            SetWindowTextW(score_hwnd, wide(&format!("{score}/100")).as_ptr());
                        }
                        let reco_hwnd = RECO_HWND.load(Ordering::SeqCst) as HWND;
                        if !reco_hwnd.is_null() {
                            SetWindowTextW(
                                reco_hwnd,
                                wide(&reco.join("\r\n")).as_ptr(),
                            );
                        }
                        append_log(&format!(
                            "Saúde do PC: {score}/100 — motivos da nota:\n{}",
                            reco.join("\n")
                        ));
                        refresh_diagnostic();
                        return 0;
                    }
                    if text.contains("Ponto de restauração criado") {
                        PROTECTED.store(true, Ordering::SeqCst);
                        mark_protected_cache();
                    }
                    append_log(&text);
                    refresh_diagnostic();
                    0
                }
                WM_APP_PROTECTION => {
                    let payload = Box::from_raw(l as *mut String);
                    let message = payload.splitn(2, '|').nth(1).unwrap_or(&payload).to_string();
                    if payload.starts_with("ELEVATE|") {
                        // Cria o ponto de verdade: pede UAC sozinho, sem
                        // depender de o usuário achar o botão certo.
                        append_log(&message);
                        let result = do_action("restart_admin");
                        if result.starts_with('✓') {
                            append_log(&result);
                            PostQuitMessage(0);
                        } else {
                            append_log("⚠ Elevação recusada: o app continua SEM ponto de restauração. Ações que mexem no sistema vão pedir confirmação extra. Para proteger, feche e abra de novo aprovando o pedido, ou use “Reiniciar como administrador”.");
                            PROTECTED.store(false, Ordering::SeqCst);
                            PROTECTION_DONE.store(true, Ordering::SeqCst);
                            set_action_buttons_enabled(true);
                            run_action_async("health_score");
                        }
                    } else {
                        let protected = payload.starts_with("OK|");
                        PROTECTED.store(protected, Ordering::SeqCst);
                        PROTECTION_DONE.store(true, Ordering::SeqCst);
                        append_log(&message);
                        set_action_buttons_enabled(true);
                        run_action_async("health_score");
                    }
                    0
                }
                WM_APP_DIAG => {
                    let text = Box::from_raw(l as *mut String);
                    let diag = DIAG_HWND.load(Ordering::SeqCst) as HWND;
                    if !diag.is_null() {
                        SetWindowTextW(diag, wide(&text.replace('\n', "\r\n")).as_ptr());
                    }
                    0
                }
                WM_APP_MONITOR => {
                    let payload = Box::from_raw(l as *mut String);
                    let f: Vec<&str> = payload.split('|').collect();
                    if f.len() == 11 {
                        let set_bar = |bar: &AtomicUsize, label: &AtomicUsize, pct: &str, text: String| {
                            let bar_hwnd = bar.load(Ordering::SeqCst) as HWND;
                            if !bar_hwnd.is_null() {
                                SendMessageW(bar_hwnd, PBM_SETPOS, pct.parse::<usize>().unwrap_or(0), 0);
                            }
                            let label_hwnd = label.load(Ordering::SeqCst) as HWND;
                            if !label_hwnd.is_null() {
                                SetWindowTextW(label_hwnd, wide(&text).as_ptr());
                            }
                        };
                        set_bar(&CPU_BAR, &CPU_LABEL, f[0], format!("{}%", f[0]));
                        set_bar(
                            &RAM_BAR,
                            &RAM_LABEL,
                            f[1],
                            format!("{}% · {} GB livres", f[1], f[2]),
                        );
                        set_bar(
                            &DISK_BAR,
                            &DISK_LABEL,
                            f[4],
                            format!("{}% · {} GB livres", f[4], f[5]),
                        );
                        let gpu_pct: f64 = f[8].parse().unwrap_or(-1.0);
                        if gpu_pct >= 0.0 {
                            let vram_text = if f[10] != "0" && f[9] != "-1.0" {
                                format!("{}% · VRAM {}/{} GB", f[8], f[9], f[10])
                            } else if f[9] != "-1.0" {
                                format!("{}% · VRAM {} GB", f[8], f[9])
                            } else {
                                format!("{}%", f[8])
                            };
                            set_bar(&GPU_BAR, &GPU_LABEL, f[8], vram_text);
                        } else {
                            set_bar(
                                &GPU_BAR,
                                &GPU_LABEL,
                                "0",
                                "sensor não exposto".into(),
                            );
                        }
                        let info = MON_INFO_HWND.load(Ordering::SeqCst) as HWND;
                        if !info.is_null() {
                            SetWindowTextW(
                                info,
                                wide(&format!(
                                    "RAM total {} GB · ligado há {} h sem reiniciar · {} processos rodando agora",
                                    f[3], f[6], f[7]
                                ))
                                .as_ptr(),
                            );
                        }
                    }
                    0
                }
                WM_APP_STARTUP => {
                    let items = Box::from_raw(l as *mut Vec<(String, String, String, bool)>);
                    let list = STARTUP_LIST_HWND.load(Ordering::SeqCst) as HWND;
                    if !list.is_null() {
                        SendMessageW(list, LB_RESETCONTENT, 0, 0);
                        for (name, location, _, enabled) in items.iter() {
                            let text = format!(
                                "[{}] {name} ({})",
                                if *enabled { "LIGADO" } else { "DESLIGADO" },
                                startup_source_label(location)
                            );
                            SendMessageW(list, LB_ADDSTRING, 0, wide(&text).as_ptr() as LPARAM);
                        }
                    }
                    if let Ok(mut stored) = STARTUP_ITEMS.lock() {
                        *stored = *items;
                    }
                    0
                }
                WM_APP_PROGRAMS => {
                    let programs = Box::from_raw(l as *mut Vec<InstalledProgram>);
                    let count = programs.len();
                    if let Ok(mut stored) = PROGRAMS.lock() {
                        *stored = *programs;
                    }
                    fill_programs_list("");
                    append_log(&format!("{count} programa(s) instalado(s) na aba Desinstalar."));
                    0
                }
                WM_APP_RESIDUES => {
                    let residues = Box::from_raw(l as *mut Vec<Residue>);
                    let count = residues.len();
                    if let Ok(mut stored) = RESIDUES.lock() {
                        *stored = *residues;
                    }
                    fill_residues_list();
                    set_action_buttons_enabled(true);
                    set_lists_enabled(true);
                    append_log(&format!(
                        "Escaneamento pronto: {count} resíduo(s) encontrado(s). Confira a lista na aba Desinstalar antes de limpar."
                    ));
                    0
                }
                WM_APP_UNINSTALL_DONE => {
                    let (message, residues) =
                        *Box::from_raw(l as *mut (String, Vec<Residue>));
                    if let Ok(mut stored) = RESIDUES.lock() {
                        *stored = residues;
                    }
                    fill_residues_list();
                    set_action_buttons_enabled(true);
                    set_lists_enabled(true);
                    append_log(&message);
                    load_programs();
                    refresh_diagnostic();
                    0
                }
                WM_APP_PROGRAM_SIZE => {
                    let (name, location, measured) =
                        *Box::from_raw(l as *mut (String, String, Option<f64>));
                    // Atualiza o programa guardado e a linha dele na lista,
                    // sem refazer a lista (não perde filtro nem seleção).
                    let mut updated: Option<(usize, InstalledProgram)> = None;
                    if let Ok(mut programs) = PROGRAMS.lock() {
                        if let Some((index, prog)) = programs.iter_mut().enumerate().find(
                            |(_, prog)| {
                                prog.name == name && prog.size_location == location
                            },
                        ) {
                            prog.size_checked = true;
                            if let Some(mb) = measured {
                                if mb > 0.0 {
                                    prog.size_mb = mb;
                                    prog.size_from_folder = true;
                                }
                            }
                            updated = Some((index, prog.clone()));
                        }
                    }
                    if let Some((index, prog)) = updated {
                        let list = PROGRAMS_LIST_HWND.load(Ordering::SeqCst) as HWND;
                        if !list.is_null() {
                            let displayed_index = DISPLAYED_PROGRAMS
                                .lock()
                                .ok()
                                .and_then(|d| d.iter().position(|i| *i == index));
                            if let Some(pos) = displayed_index {
                                let sel = SendMessageW(list, LB_GETCURSEL, 0, 0);
                                SendMessageW(list, LB_DELETESTRING, pos, 0);
                                SendMessageW(
                                    list,
                                    LB_INSERTSTRING,
                                    pos,
                                    wide(&program_list_text(&prog)).as_ptr() as LPARAM,
                                );
                                if sel >= 0 {
                                    SendMessageW(list, LB_SETCURSEL, sel as usize, 0);
                                }
                            }
                        }
                        if let Some(selected) = selected_program() {
                            if selected.name == name
                                && selected.size_location == location
                            {
                                let detail =
                                    PROGRAM_DETAIL_HWND.load(Ordering::SeqCst) as HWND;
                                if !detail.is_null() {
                                    let text =
                                        program_detail_text(&selected, Some(measured));
                                    SetWindowTextW(
                                        detail,
                                        wide(&text.replace('\n', "\r\n")).as_ptr(),
                                    );
                                }
                            }
                        }
                    }
                    0
                }
                WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                    let hdc = w as HDC;
                    SetTextColor(hdc, LILAC);
                    SetBkMode(hdc, 1); // TRANSPARENT
                    CreateSolidBrush(BG) as LRESULT
                }
                WM_DRAWITEM => {
                    let item = &*(l as *const DrawItemStruct);
                    let pressed = item.item_state & ODS_SELECTED != 0;
                    let disabled = item.item_state & ODS_DISABLED != 0;
                    let tab_active = (900..=905).contains(&item.ctl_id)
                        && CURRENT_TAB.load(Ordering::SeqCst) == (item.ctl_id as usize - 899);
                    let fill = CreateSolidBrush(if disabled {
                        BG
                    } else if pressed || tab_active {
                        MAGENTA
                    } else {
                        DEEP
                    });
                    FillRect(item.h_dc, &item.rc_item, fill);
                    DeleteObject(fill);
                    let border = CreateSolidBrush(if disabled { DEEP } else if pressed { GOLD } else { VIOLET });
                    FrameRect(item.h_dc, &item.rc_item, border);
                    DeleteObject(border);
                    let mut buf = [0u16; 256];
                    let len = GetWindowTextW(item.hwnd_item, buf.as_mut_ptr(), 256);
                    SetTextColor(item.h_dc, if disabled { rgb(0x8A, 0x7A, 0x9E) } else { WARM });
                    SetBkMode(item.h_dc, 1);
                    let mut rect = item.rc_item;
                    DrawTextW(
                        item.h_dc,
                        buf.as_ptr(),
                        len,
                        &mut rect,
                        DT_CENTER | DT_VCENTER | DT_WORDBREAK,
                    );
                    1
                }
                _ => DefWindowProcW(hwnd, msg, w, l),
            }
        }
    }

    pub fn run() {
        unsafe {
            let icc = InitCommonControlsEx {
                size: std::mem::size_of::<InitCommonControlsEx>() as u32,
                icc: 0x0000_0020, // ICC_PROGRESS_CLASS
            };
            InitCommonControlsEx(&icc);
            let instance = GetModuleHandleW(std::ptr::null());
            let class_name = wide("OtimizadorDoCovilRust");
            let wc = WndClassW {
                style: 0,
                lpfn_wnd_proc: Some(wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: instance,
                h_icon: LoadIconW(instance, 1usize as LPCWSTR),
                h_cursor: LoadCursorW(std::ptr::null_mut(), 32512usize as LPCWSTR),
                hbr_background: CreateSolidBrush(BG),
                lpsz_menu_name: std::ptr::null(),
                lpsz_class_name: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                wide("Otimizador do Covil").as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_THICKFRAME,
                i32::MIN, i32::MIN, 1040, 880,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null_mut(),
            );
            if hwnd.is_null() {
                MessageBoxW(
                    std::ptr::null_mut(),
                    wide("Não consegui abrir a janela do Otimizador do Covil.").as_ptr(),
                    wide("Otimizador do Covil").as_ptr(),
                    MB_ICONWARNING,
                );
                return;
            }
            let icon = LoadIconW(instance, 1usize as LPCWSTR);
            if !icon.is_null() {
                SendMessageW(hwnd, 0x0080, 1, icon as LPARAM); // WM_SETICON ICON_BIG
                SendMessageW(hwnd, 0x0080, 0, icon as LPARAM); // WM_SETICON ICON_SMALL
            }
            ShowWindow(hwnd, 5); // SW_SHOW
            UpdateWindow(hwnd);
            let mut msg = Msg {
                hwnd: std::ptr::null_mut(),
                message: 0,
                w_param: 0,
                l_param: 0,
                time: 0,
                pt: Point { x: 0, y: 0 },
                l_private: 0,
            };
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn main() {
    if residue_helper_mode() || action_helper_mode() {
        return;
    }
    #[cfg(windows)]
    win::run();
    #[cfg(not(windows))]
    {
        // Fora do Windows serve só para conferir a lógica; o app é para Windows.
        println!("Otimizador do Covil (Rust nativo) — aplicativo para Windows.");
        println!("{}", diagnostic());
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_desinstalador_com_aspas() {
        let (exe, args) =
            split_uninstall_command(r#""C:\Program Files\Claude\uninstall.exe" /S"#).unwrap();
        assert_eq!(exe, r"C:\Program Files\Claude\uninstall.exe");
        assert_eq!(args, "/S");
    }

    #[test]
    fn separa_desinstalador_sem_aspas_com_espacos() {
        let (exe, args) =
            split_uninstall_command(r"C:\Program Files\App\unins000.exe /VERYSILENT").unwrap();
        assert_eq!(exe, r"C:\Program Files\App\unins000.exe");
        assert_eq!(args, "/VERYSILENT");
    }

    #[test]
    fn separa_msi() {
        let (exe, args) =
            split_uninstall_command(r"MsiExec.exe /X{1234-ABCD} /passive").unwrap();
        assert_eq!(exe, "MsiExec.exe");
        assert_eq!(args, "/X{1234-ABCD} /passive");
    }

    #[test]
    fn quebra_argumentos_com_aspas() {
        assert_eq!(
            split_windows_args(r#"/S /D=C:\Program Files\App"#),
            vec!["/S", r"/D=C:\Program", r"Files\App"]
        );
        assert_eq!(
            split_windows_args(r#"--uninstall "C:\Program Files\App""#),
            vec!["--uninstall", r"C:\Program Files\App"]
        );
    }

    #[test]
    fn le_installdir_do_manifesto_steam() {
        let acf = "\"AppState\" { \"appid\" \"1091500\" \"installdir\" \"Cyberpunk 2077\" }";
        assert_eq!(vdf_value(acf, "installdir"), Some("Cyberpunk 2077"));
        assert_eq!(vdf_value(acf, "path"), None);
    }

    #[test]
    fn tamanho_legivel() {
        assert_eq!(format_size_mb(0.1), "0,1 MB");
        assert_eq!(format_size_mb(850.0), "850 MB");
        assert_eq!(format_size_mb(2048.0), "2,0 GB");
    }
    #[test]
    fn deduplica_inicializacao_de_fontes_distintas() {
        // Print real do Lutino (28/12/2026): AMDNoiseSuppression aparecia
        // 3x (HKLM, HKCU e HKLM 32 bits) e a contagem ia a 11.
        let items = vec![
            (
                "AMDNoiseSuppression".to_string(),
                r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run".to_string(),
                r#""C:\Program Files\AMD\AMDNoiseSuppression.exe" -background"#.to_string(),
                true,
            ),
            (
                "AMDNoiseSuppression".to_string(),
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run".to_string(),
                r"C:\Program Files\AMD\AMDNoiseSuppression.exe".to_string(),
                false,
            ),
            (
                "amdnoisesuppression".to_string(),
                r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run".to_string(),
                r"C:/Program Files/AMD/AMDNoiseSuppression.exe /silent".to_string(),
                true,
            ),
            (
                "Discord".to_string(),
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run".to_string(),
                r#""C:\Users\lutino\AppData\Local\Discord\Update.exe" --processStart Discord.exe"#
                    .to_string(),
                false,
            ),
            (
                "Tailscale".to_string(),
                r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run".to_string(),
                r"C:\Program Files\Tailscale\tailscale-ipn.exe".to_string(),
                true,
            ),
        ];
        let deduped = dedupe_startup_items(items);
        assert_eq!(deduped.len(), 3);
        let amd = &deduped[0];
        assert_eq!(amd.0, "AMDNoiseSuppression");
        // Qualquer fonte ligada = programa abre junto: LIGADO.
        assert!(amd.3);
        // Todos os locais guardados p/ o liga/desliga alcançar tudo.
        assert_eq!(amd.1.lines().count(), 3);
        assert_eq!(startup_source_label(&amd.1), "HKLM+HKCU+HKLM 32 bits");
        assert!(!deduped[1].3);
    }

    #[test]
    fn normaliza_executavel_da_inicializacao() {
        assert_eq!(
            normalize_startup_exe(r#""C:\Program Files\App\app.exe" --minimized"#),
            r"c:\program files\app\app.exe"
        );
        assert_eq!(
            normalize_startup_exe(r"C:\Program Files\App\app.exe /silent"),
            r"c:\program files\app\app.exe"
        );
        assert_eq!(normalize_startup_exe(""), "");
    }
}
