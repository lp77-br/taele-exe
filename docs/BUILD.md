# Compilando o Taele Online Launcher

Este repositório inclui o **código-fonte completo** do launcher. Qualquer pessoa pode auditar o código e gerar o próprio executável — não é necessário confiar nos binários publicados em [Releases](https://github.com/lp77-br/taele-exe/releases).

O app é um **wrapper remoto**: ele não contém o jogo, apenas uma janela WebView2 que carrega `https://taele.online/`. Não há telemetria, analytics, mineração, persistência oculta ou código ofuscado.

---

## Pré-requisitos (Windows)

| Ferramenta | Versão / observação |
|---|---|
| **Rust** (toolchain MSVC) | `rustup default stable-x86_64-pc-windows-msvc` |
| **Visual Studio Build Tools** | workload **"Desenvolvimento para desktop com C++"** (linker MSVC) |
| **Node.js** | 20 ou superior (só para o CLI do Tauri) |
| **WebView2 Runtime** | Já vem no Windows 10/11 atualizados; se faltar, o app instala sozinho |

Instale o Rust em <https://rustup.rs/> e o Node em <https://nodejs.org/>.

> O `cargo` precisa estar no `PATH`. Se o terminal foi aberto antes da instalação, reabra-o.

---

## Build em 3 comandos

Na raiz do repositório (PowerShell):

```powershell
npm install                    # instala o CLI do Tauri (uma vez)

cargo clean --manifest-path src-tauri\Cargo.toml   # opcional: build do zero

npm run build:nsis             # build release + instalador NSIS
```

Saídas:

```text
src-tauri\target\release\taele-online.exe                          # PORTÁTIL
src-tauri\target\release\bundle\nsis\Taele Online_1.1.0_x64-setup.exe   # INSTALADOR
```

O primeiro build demora alguns minutos (compila ~450 crates) e baixa NSIS automaticamente. Builds seguintes são bem mais rápidos.

### Outros comandos úteis

```powershell
npm run dev        # roda em modo desenvolvimento (abre a janela)
npm run build      # build com os bundles definidos em tauri.conf.json
```

### Só o executável portátil

```powershell
npx tauri build --no-bundle
# saída: src-tauri\target\release\taele-online.exe
```

O WebView2Loader é **estático** (feature padrão do Tauri v2): o `.exe` é autocontido e não precisa de DLL solta.

---

## Estrutura do projeto

```text
.
├── package.json                    # scripts npm (Tauri CLI, sem frontend)
├── icon.png                        # arte da logo oficial (fonte dos ícones)
├── tools/
│   ├── generate-icons.py           # gera icons/ em NEAREST (sem blur)
│   └── generate-installer-bitmaps.py  # sidebar/header do instalador NSIS
├── docs/BUILD.md                   # este arquivo
└── src-tauri/
    ├── Cargo.toml                  # deps: tauri, tauri-plugin-opener, tokio, http
    ├── build.rs                    # tauri_build::build()
    ├── tauri.conf.json             # janela, CSP, bundle, NSIS
    ├── intro.html                  # tela de créditos (6 s, embutida)
    ├── offline.html                # tela "Sem conexão" (embutida)
    ├── capabilities/
    │   ├── default.json            # core + opener só para o TikTok
    │   └── remote-opener.json      # origem remota: opener só para o TikTok
    ├── icons/                      # PNGs, .ico multissize e bitmaps do NSIS
    └── src/
        ├── main.rs                 # entrypoint (sem console em release)
        └── lib.rs                  # toda a lógica: janela, navegação, intro,
                                    # offline, WebView2, atalhos, marca d'água
```

---

## O que o código faz (resumo auditável)

- **`lib.rs` → `ensure_webview2_runtime()`**: consulta o registro do EdgeUpdate; se o runtime faltar, baixa o bootstrapper oficial da Microsoft (`go.microsoft.com/fwlink/p/?LinkId=2124703`), executa `/silent /install` e revalida.
- **Janela**: criada a partir de `tauri.conf.json` (`"create": false`), com clamp à área útil do monitor (`preventOverflow` + `work_area()`).
- **Navegação externa**: `on_navigation` e `on_new_window` abrem `http(s)` fora de `taele.online` no navegador padrão via `tauri-plugin-opener` e **negam** a navegação/janela interna.
- **Links `_blank`**: shim document-start converte cliques em `window.open`, capturado pelo handler nativo.
- **Intro (1ª vez e a cada 10)**: contador persistente `%APPDATA%\com.taeleonline.app\launch-count`; a intro de 6 s (`intro://localhost/`) aparece na execução 1 e em toda execução múltipla de 10, depois navega para o jogo ou para `offline://localhost/`. Instalações antigas sem contador (só com `.initialized`) são tratadas como execução 1.
- **Offline com fallback**: pre-check DNS + TCP 443 (`taele.online:443`, timeout 2 s, até 4 endereços resolvidos) antes de navegar. Uma thread monitora o estado de carga (`Intro`/`AwaitingGame`/`Playing`/`Offline`): no `Finished` da página do jogo, o Rust sonda o conteúdo via `eval_with_callback` (páginas de erro do Chromium, como `ERR_TIMED_OUT`, não são aceitas como jogo carregado) com verificação atrasada de 4 s como rede de segurança; se o jogo não confirmar carga em 25 s, navega para `offline://localhost/`. Com a fase `Offline`, tenta reconectar a cada 3 s assim que o servidor voltar a responder; a própria `offline.html` também sonda a rede a cada 5 s.
- **Anti-fullscreen automático**: script de inicialização substitui periodicamente `autoFull`/`goFull` por noop e nega `requestFullscreen` apenas quando a chamada vem dessas funções (pilha com `autoFull`/`goFull`); `screen.orientation.lock` continua neutralizado. O fullscreen **manual** (botão do jogo, **F11** ou outros atalhos) funciona normalmente — o handler de F11 alterna a tela cheia da página.
- **Marca d'água**: `@LP77.BR` apenas no canto inferior esquerdo (some após 5 s), apenas nas execuções sem intro; clique abre o TikTok via opener.
- **Atalhos**: primeira execução cria `Taele Online.lnk` no Menu Iniciar e no Desktop via WScript.Shell.
- **Processos-filho sem console**: todos os processos-filho de console (`reg`, `curl`, `powershell` e o instalador do WebView2) são lançados com `CREATE_NO_WINDOW`, então nenhuma janela de CMD pisca ao abrir o app (inclusive na primeira execução, com download/instalação do runtime).
- **CSP**: restrita a `taele.online`/subdomínios + subrecursos mínimos do Stripe (pagamentos do site).

### Variáveis de ambiente de teste (inertes no uso normal)

O código contém dois hooks usados durante o desenvolvimento. Sem essas variáveis definidas, nada acontece:

| Variável | Efeito |
|---|---|
| `TAELE_SELFTEST_LINKS=1` | Abre `checkout.stripe.com` em +3 s e navega para `example.com` em +6 s (testa o roteamento de links externos). |
| `TAELE_WV2_ASSUME_MISSING=1` | Finge que o WebView2 não está instalado (testa o download/instalação do runtime). |

---

## Verificando os binários publicados

1. **Compare o SHA-256** com o publicado na release:

   ```powershell
   Get-FileHash .\Taele-Online-Setup-1.1.0.exe -Algorithm SHA256
   ```

2. **Compile você mesmo** com os comandos acima e compare o comportamento com o binário baixado.
3. **Inspecione o `.exe`**: ele não contém o jogo, apenas o runtime Rust/Tauri e os HTMLs embutidos (`intro.html`, `offline.html`) — ambos presentes neste repositório.
4. **Rede**: o app só se conecta a `taele.online` (e ao `go.microsoft.com`/EdgeUpdate se o WebView2 precisar ser instalado).

> Hashes de build podem variar entre máquinas (timestamps/caminhos embutidos pelo linker). A verificação recomendada é compilar e comparar o **comportamento**, não exigir hash idêntico.

---

## Licença e limites

O código é publicado para **transparência e auditoria**. O [EULA](../LICENSE.txt) continua valendo: é proibido usar comercialmente, modificar/redistribuir sem autorização, aplicar cheats ou burlar segurança. O Taele Online e suas marcas pertencem à **Donofres Studio**; este projeto não tem afiliação oficial.
