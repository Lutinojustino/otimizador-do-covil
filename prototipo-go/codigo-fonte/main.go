package main

import (
	"context"
	"embed"
	"encoding/json"
	"fmt"
	"io/fs"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"time"
)

//go:embed web
var webFS embed.FS

type actionRequest struct {
	ID string `json:"id"`
}

type actionResult struct {
	OK      bool   `json:"ok"`
	Title   string `json:"title"`
	Message string `json:"message"`
	Detail  string `json:"detail,omitempty"`
}

func main() {
	sub, err := fs.Sub(webFS, "web")
	if err != nil {
		panic(err)
	}
	mux := http.NewServeMux()
	mux.Handle("/", http.FileServer(http.FS(sub)))
	mux.HandleFunc("/api/system", handleSystem)
	mux.HandleFunc("/api/action", handleAction)

	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		fmt.Println("Erro ao iniciar o Otimizador do Covil:", err)
		fmt.Println("Pressione Enter para sair.")
		fmt.Scanln()
		os.Exit(1)
	}
	url := "http://" + ln.Addr().String() + "/"
	fmt.Println("🔮 Otimizador do Covil rodando em", url)
	fmt.Println("O navegador vai abrir sozinho. Para fechar o app, feche esta janela.")
	openBrowser(url)
	http.Serve(ln, mux)
}

func openBrowser(url string) {
	var cmd *exec.Cmd
	switch runtime.GOOS {
	case "windows":
		cmd = exec.Command("rundll32", "url.dll,FileProtocolHandler", url)
	case "darwin":
		cmd = exec.Command("open", url)
	default:
		cmd = exec.Command("xdg-open", url)
	}
	cmd.Start()
}

func writeJSON(w http.ResponseWriter, v any) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	json.NewEncoder(w).Encode(v)
}

func isWindows() bool { return runtime.GOOS == "windows" }

func run(ctx context.Context, name string, args ...string) (string, error) {
	cmd := exec.CommandContext(ctx, name, args...)
	out, err := cmd.CombinedOutput()
	return strings.TrimSpace(string(out)), err
}

func runPS(script string, timeout time.Duration) (string, error) {
	if !isWindows() {
		return "", fmt.Errorf("esta ação só funciona no Windows")
	}
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	return run(ctx, "powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script)
}

func handleSystem(w http.ResponseWriter, r *http.Request) {
	if !isWindows() {
		host, _ := os.Hostname()
		writeJSON(w, map[string]any{
			"isWindows": false, "demo": true, "hostname": host,
			"os":         runtime.GOOS + " (demonstração — abra no Windows para otimizar)",
			"cpu":        fmt.Sprintf("%d núcleos lógicos", runtime.NumCPU()),
			"ramTotalGB": 0, "ramFreeGB": 0, "diskTotalGB": 0, "diskFreeGB": 0,
			"tempMB": 0, "uptimeHours": 0, "powerPlan": "—", "gameMode": "—",
			"transparency": "—", "startupCount": 0,
		})
		return
	}
	script := `
$ErrorActionPreference='SilentlyContinue'
$os=Get-CimInstance Win32_OperatingSystem
$cpu=Get-CimInstance Win32_Processor | Select-Object -First 1
$disk=Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$env:SystemDrive'"
$tempBytes=(Get-ChildItem $env:TEMP -Recurse -File -Force | Measure-Object Length -Sum).Sum
if(-not $tempBytes){$tempBytes=0}
$plan=(powercfg /getactivescheme) -join ' '
$game=(Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar').AutoGameModeEnabled
$transp=(Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize').EnableTransparency
$startup=@(Get-CimInstance Win32_StartupCommand).Count
[pscustomobject]@{
 isWindows=$true; demo=$false; hostname=$env:COMPUTERNAME
 os="$($os.Caption) $($os.Version)"
 cpu=$cpu.Name.Trim()
 ramTotalGB=[math]::Round($os.TotalVisibleMemorySize/1MB,1)
 ramFreeGB=[math]::Round($os.FreePhysicalMemory/1MB,1)
 diskTotalGB=[math]::Round($disk.Size/1GB,1)
 diskFreeGB=[math]::Round($disk.FreeSpace/1GB,1)
 tempMB=[math]::Round($tempBytes/1MB,1)
 uptimeHours=[math]::Round(((Get-Date)-$os.LastBootUpTime).TotalHours,1)
 powerPlan=$plan
 gameMode=if($game -eq 1){'Ligado'}elseif($game -eq 0){'Desligado'}else{'Padrão do Windows'}
 transparency=if($transp -eq 0){'Desligada'}else{'Ligada'}
 startupCount=$startup
} | ConvertTo-Json -Compress`
	out, err := runPS(script, 30*time.Second)
	if err != nil || !strings.HasPrefix(out, "{") {
		writeJSON(w, map[string]any{"isWindows": true, "error": "Não consegui ler o diagnóstico agora. Tente atualizar em alguns segundos.", "detail": out})
		return
	}
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	fmt.Fprint(w, out)
}

// backupOnce guarda o estado anterior (plano de energia e chaves que mexemos)
// num arquivo ao lado do .exe, só na primeira alteração.
func backupOnce() {
	if !isWindows() {
		return
	}
	dir := "."
	if exe, err := os.Executable(); err == nil {
		dir = filepath.Dir(exe)
	}
	path := filepath.Join(dir, "backup-otimizador.json")
	if _, err := os.Stat(path); err == nil {
		return
	}
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	plan, _ := run(ctx, "powercfg", "/getactivescheme")
	game, _ := run(ctx, "reg", "query", `HKCU\Software\Microsoft\GameBar`, "/v", "AutoGameModeEnabled")
	transp, _ := run(ctx, "reg", "query", `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`, "/v", "EnableTransparency")
	data, _ := json.MarshalIndent(map[string]string{
		"criado_em": time.Now().Format(time.RFC3339), "plano_energia": plan,
		"game_mode": game, "transparencia": transp,
	}, "", "  ")
	os.WriteFile(path, data, 0644)
}

func regDword(path, name string, value int) (string, error) {
	backupOnce()
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	return run(ctx, "reg", "add", path, "/v", name, "/t", "REG_DWORD", "/d", fmt.Sprint(value), "/f")
}

func setPower(guid string) (string, error) {
	backupOnce()
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	return run(ctx, "powercfg", "/setactive", guid)
}

func openTarget(target string) error {
	if !isWindows() {
		return fmt.Errorf("esta ação só funciona no Windows")
	}
	return exec.Command("rundll32", "url.dll,FileProtocolHandler", target).Start()
}

func startTool(name string) error {
	if !isWindows() {
		return fmt.Errorf("esta ação só funciona no Windows")
	}
	return exec.Command(name).Start()
}

func cleanTemp() actionResult {
	if !isWindows() {
		return fail("Limpeza de temporários", "Esta ação só funciona no Windows.")
	}
	dirs := []string{os.Getenv("TEMP"), filepath.Join(os.Getenv("SystemRoot"), "Temp")}
	cutoff := time.Now().Add(-24 * time.Hour)
	var freed int64
	var removed, skipped int
	for _, dir := range dirs {
		if dir == "" {
			continue
		}
		filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
			if err != nil || d.IsDir() {
				return nil
			}
			info, err := d.Info()
			if err != nil || info.ModTime().After(cutoff) {
				skipped++
				return nil
			}
			size := info.Size()
			if err := os.Remove(path); err != nil {
				skipped++ // em uso ou sem permissão: ignora, sem forçar
				return nil
			}
			freed += size
			removed++
			return nil
		})
	}
	return ok("Temporários limpos",
		fmt.Sprintf("Liberados %.1f MB em %d arquivo(s) com mais de 1 dia.", float64(freed)/1024/1024, removed),
		fmt.Sprintf("%d arquivo(s) recentes ou em uso foram mantidos.", skipped))
}

func ok(title, msg, detail string) actionResult {
	return actionResult{OK: true, Title: title, Message: msg, Detail: detail}
}
func fail(title, msg string) actionResult {
	return actionResult{OK: false, Title: title, Message: msg}
}

func doAction(id string) actionResult {
	switch id {
	case "clean_temp":
		return cleanTemp()
	case "empty_recycle":
		out, err := runPS("Clear-RecycleBin -Force -ErrorAction Stop; 'ok'", 60*time.Second)
		if err != nil {
			return fail("Lixeira", "Não consegui esvaziar a Lixeira. "+out)
		}
		return ok("Lixeira esvaziada", "A Lixeira foi esvaziada.", "")
	case "flush_dns":
		if !isWindows() {
			return fail("DNS", "Esta ação só funciona no Windows.")
		}
		ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
		defer cancel()
		out, err := run(ctx, "ipconfig", "/flushdns")
		if err != nil {
			return fail("DNS", "Não consegui limpar o cache de DNS. "+out)
		}
		return ok("Cache de DNS limpo", "Ajuda quando um site ou jogo não resolve o endereço.", out)
	case "ping_test":
		if !isWindows() {
			return fail("Teste de rede", "Esta ação só funciona no Windows.")
		}
		ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
		defer cancel()
		out, err := run(ctx, "ping", "-n", "4", "8.8.8.8")
		if err != nil && out == "" {
			return fail("Teste de rede", "Sem resposta no teste de ping.")
		}
		return ok("Teste de rede feito", "Veja a média no detalhe. Perda de pacotes = problema de conexão, não de otimização.", out)
	case "power_high":
		out, err := setPower("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c") // Alto desempenho
		if err != nil {
			return fail("Energia", "Não consegui trocar o plano. "+out)
		}
		return ok("Alto desempenho ligado", "Bom para jogo e live. Consome mais energia.", "")
	case "power_balanced":
		out, err := setPower("381b4222-f694-41f0-9685-ff5bb260df2e") // Equilibrado
		if err != nil {
			return fail("Energia", "Não consegui trocar o plano. "+out)
		}
		return ok("Plano Equilibrado", "Voltou ao padrão recomendado do Windows.", "")
	case "game_mode_on":
		if _, err := regDword(`HKCU\Software\Microsoft\GameBar`, "AllowAutoGameMode", 1); err != nil {
			return fail("Modo de Jogo", err.Error())
		}
		if _, err := regDword(`HKCU\Software\Microsoft\GameBar`, "AutoGameModeEnabled", 1); err != nil {
			return fail("Modo de Jogo", err.Error())
		}
		return ok("Modo de Jogo ligado", "O Windows prioriza o jogo e segura atualizações em segundo plano.", "")
	case "transparency_off":
		if _, err := regDword(`HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`, "EnableTransparency", 0); err != nil {
			return fail("Transparência", err.Error())
		}
		return ok("Transparência desligada", "Menos efeito visual, um pouco menos de carga na GPU. Reversível aqui mesmo.", "")
	case "transparency_on":
		if _, err := regDword(`HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`, "EnableTransparency", 1); err != nil {
			return fail("Transparência", err.Error())
		}
		return ok("Transparência ligada", "Visual padrão de volta.", "")
	case "visual_performance":
		if _, err := regDword(`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects`, "VisualFXSetting", 2); err != nil {
			return fail("Efeitos visuais", err.Error())
		}
		return ok("Efeitos visuais reduzidos", "Ajustado para desempenho. Alguns efeitos só mudam após sair e entrar de novo.", "")
	case "visual_default":
		if _, err := regDword(`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects`, "VisualFXSetting", 0); err != nil {
			return fail("Efeitos visuais", err.Error())
		}
		return ok("Efeitos visuais no padrão", "O Windows volta a decidir os efeitos.", "")
	case "modo_live":
		var steps []string
		for _, step := range []string{"power_high", "game_mode_on", "transparency_off", "flush_dns"} {
			r := doAction(step)
			mark := "✓"
			if !r.OK {
				mark = "✗"
			}
			steps = append(steps, mark+" "+r.Title)
		}
		return ok("Modo Live aplicado", "Energia em alto desempenho, Modo de Jogo ligado, transparência desligada e DNS limpo.", strings.Join(steps, "\n"))
	case "reverter_live":
		var steps []string
		for _, step := range []string{"power_balanced", "transparency_on"} {
			r := doAction(step)
			mark := "✓"
			if !r.OK {
				mark = "✗"
			}
			steps = append(steps, mark+" "+r.Title)
		}
		return ok("Modo Live revertido", "Energia no Equilibrado e transparência de volta. O Modo de Jogo fica ligado, porque não prejudica o uso normal.", strings.Join(steps, "\n"))
	case "restore_point":
		out, err := runPS("Enable-ComputerRestore -Drive $env:SystemDrive; Checkpoint-Computer -Description 'Antes da otimizacao do Covil' -RestorePointType MODIFY_SETTINGS; 'ok'", 120*time.Second)
		if err != nil {
			return fail("Ponto de restauração", "Não consegui criar. Normalmente é falta de permissão de administrador ou a Proteção do Sistema está desligada. Rode o app como administrador e tente de novo. "+out)
		}
		return ok("Ponto de restauração criado", "Se algo der errado depois, dá para voltar o Windows a este estado.", "")
	case "sfc":
		_, err := runPS("Start-Process powershell -Verb RunAs -ArgumentList '-NoExit','-Command','sfc /scannow'", 30*time.Second)
		if err != nil {
			return fail("Verificação do Windows", "Não consegui abrir a verificação (precisa aprovar o pedido de administrador).")
		}
		return ok("Verificação aberta", "Aprove o pedido de administrador. O SFC demora alguns minutos e mostra o resultado na janela que abriu.", "")
	case "open_startup":
		if err := openTarget("ms-settings:startupapps"); err != nil {
			return fail("Inicialização", err.Error())
		}
		return ok("Apps de inicialização abertos", "Desligue só o que você reconhece e não precisa abrir junto com o Windows. Na dúvida, não desligue.", "")
	case "open_storage":
		if err := openTarget("ms-settings:storagesense"); err != nil {
			return fail("Armazenamento", err.Error())
		}
		return ok("Armazenamento aberto", "Use o Sensor de Armazenamento do próprio Windows para limpeza automática.", "")
	case "open_update":
		if err := openTarget("ms-settings:windowsupdate"); err != nil {
			return fail("Windows Update", err.Error())
		}
		return ok("Windows Update aberto", "Driver e sistema atualizados valem mais que qualquer 'otimizador milagroso'.", "")
	case "open_focus":
		if err := openTarget("ms-settings:quiethours"); err != nil {
			return fail("Não perturbe", err.Error())
		}
		return ok("Não perturbe aberto", "Ative antes da live para notificação não aparecer na tela.", "")
	case "open_task_manager":
		if err := startTool("taskmgr.exe"); err != nil {
			return fail("Gerenciador de Tarefas", err.Error())
		}
		return ok("Gerenciador de Tarefas aberto", "Veja quem está comendo CPU, memória e disco antes de culpar o Windows.", "")
	case "open_disk_cleanup":
		if err := startTool("cleanmgr.exe"); err != nil {
			return fail("Limpeza de Disco", err.Error())
		}
		return ok("Limpeza de Disco aberta", "Ferramenta oficial do Windows para arquivos de sistema antigos.", "")
	case "open_defrag":
		if err := startTool("dfrgui.exe"); err != nil {
			return fail("Otimizar unidades", err.Error())
		}
		return ok("Otimizar unidades aberto", "Em SSD é TRIM automático; em HD é desfragmentação. Não force toda hora.", "")
	default:
		return fail("Ação desconhecida", "Esta ação não existe nesta versão.")
	}
}

func handleAction(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		http.Error(w, "método não permitido", http.StatusMethodNotAllowed)
		return
	}
	var req actionRequest
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeJSON(w, fail("Pedido inválido", "Não entendi a ação pedida."))
		return
	}
	writeJSON(w, doAction(req.ID))
}
