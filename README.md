<p align="center">
  <img src="assets/icon.png" width="160" alt="Taele Online Launcher">
</p>

<h1 align="center">Taele Online Launcher</h1>

<p align="center">
  Cliente desktop leve para Windows que abre o <strong>Taele Online</strong> direto do seu PC,<br>
  sem navegador e sem barra de endereços.
</p>

<p align="center">
  <a href="https://github.com/lp77-br/taele-exe/releases/latest"><strong>⬇️ Baixar a versão mais recente</strong></a>
</p>

---

## 📥 Download

Baixe **um** dos dois arquivos em [Releases](https://github.com/lp77-br/taele-exe/releases/latest):

| Arquivo | Tipo | Ideal para |
|---|---|---|
| `Taele-Online-Setup-1.1.0.exe` | **Instalador** (recomendado) | Instala no seu usuário, cria atalho no Menu Iniciar e no Desktop, mostra o EULA e permite desinstalar pelo Windows. |
| `Taele-Online-Portable-1.1.0.exe` | **Portátil** | Um único `.exe`, sem instalação. Rode de qualquer pasta ou pendrive. |

> Os dois são o **mesmo aplicativo**. O instalador é mais prático para o dia a dia; o portátil serve para testar ou levar em outro PC.

> 🔍 **Prefere não confiar em binários?** O código-fonte completo está neste repositório e pode ser compilado por qualquer pessoa — veja [docs/BUILD.md](docs/BUILD.md).

### Requisitos

- Windows 10 ou 11 (64 bits)
- Conexão com a internet
- **Microsoft Edge WebView2 Runtime** — se não estiver instalado, o próprio app baixa e instala o componente oficial da Microsoft automaticamente antes de abrir.

### Aviso do Windows (SmartScreen)

> O app não possui assinatura digital paga, então o Windows pode exibir *"O Windows protegeu seu PC"* na primeira execução. Clique em **Mais informações → Executar assim mesmo**. Baixe apenas deste repositório oficial.

---

## ✨ O que ele faz

- **Sempre atualizado:** a janela carrega `https://taele.online/` diretamente. Não existe uma cópia do jogo no app — qualquer atualização do site aparece na hora.
- **Login do próprio site:** usuário e senha são os do Taele Online. Nada de OAuth, pop-ups ou coleta de credenciais pelo launcher.
- **Sessão persistente:** cookies e `localStorage` ficam salvos no WebView2 e sobrevivem a fechar/abrir o app.
- **Tela offline com fallback automático:** sem conexão — ou se o carregamento do jogo falhar no meio do caminho — aparece *"Sem conexão com os servidores de Taele"* com botão **Tentar Novamente**; quando a conexão volta, o jogo recarrega sozinho.
- **Links externos no navegador padrão:** pagamentos (Stripe), links de `_blank`, Ctrl/Shift/clique do meio etc. abrem no seu navegador (Chrome, Edge, Brave, Firefox…), nunca dentro do app. A janela principal continua no jogo.
- **Tela cheia só manual:** o fullscreen automático do jogo é bloqueado, mas você pode entrar em tela cheia quando quiser — pelo botão do jogo, pela tecla **F11** ou outros atalhos manuais.
- **Intro de créditos:** uma tela de créditos de 6 segundos aparece na primeira execução e **a cada 10 aberturas** do app.
- **Marca d'água discreta:** `@LP77.BR` no canto inferior esquerdo (some após 5 s) nas execuções sem intro; ao clicar, abre o TikTok do desenvolvedor.
- **Interface em português:** instalador em pt-BR com o EULA completo e ícone em pixel art.

<p align="center">
  <img src="assets/screenshot-game.png" width="640" alt="Janela do Taele Online Launcher">
</p>

---

## 🚀 Como usar

### Instalador

1. Baixe `Taele-Online-Setup-1.1.0.exe`.
2. Execute e aceite o EULA.
3. Ao final, abra pelo atalho **Taele Online** no Menu Iniciar ou no Desktop.
4. Para remover: **Configurações → Aplicativos → Taele Online → Desinstalar**.

### Portátil

1. Baixe `Taele-Online-Portable-1.1.0.exe`.
2. Coloque em qualquer pasta (não precisa instalar).
3. Execute. Os dados de sessão ficam em `%LOCALAPPDATA%\com.taeleonline.app\`.

<p align="center">
  <img src="assets/screenshot-installer.png" width="420" alt="Instalador do Taele Online">
  <img src="assets/screenshot-eula.png" width="420" alt="EULA no instalador">
</p>

---

## 🔒 Privacidade e segurança

- O launcher **não coleta dados**, não tem analytics e não envia informações para servidores do desenvolvedor.
- O login acontece no site oficial `taele.online`, dentro do WebView2, e a sessão fica apenas na sua máquina.
- A navegação do app é restrita ao domínio do jogo; qualquer destino externo é aberto no seu navegador padrão.
- O instalador e o portátil são **não assinados** (sem certificado comercial). Confira os hashes abaixo e baixe apenas deste repositório.

### Hashes SHA-256 (versão 1.1.0)

```text
Taele-Online-Setup-1.1.0.exe      FD8EB704724EC256F2C5A8A9A578563D813B5ACB7C235711AA7AB04ECDC1AC45
Taele-Online-Portable-1.1.0.exe   A3BEAA3674F354D885A0C14670718548105B9D80246E2DE828F2E461CC28152E
```

No PowerShell: `Get-FileHash .\Taele-Online-Setup-1.1.0.exe -Algorithm SHA256`

---

## 🔍 Código-fonte e verificação

Este repositório inclui o **código-fonte completo** do launcher (`src-tauri/`), sem ofuscação, telemetria ou bibliotecas fechadas. Qualquer pessoa pode ler, compilar e comparar o comportamento com os binários publicados.

```powershell
npm install
npm run build:nsis
```

- Instruções detalhadas, estrutura do projeto e pré-requisitos: **[docs/BUILD.md](docs/BUILD.md)**
- O app é um wrapper remoto: não empacota o jogo, apenas abre `https://taele.online/` no WebView2.
- Build oficial: Tauri v2 + Rust (MSVC) + WebView2, com `WebView2Loader` estático (sem DLL solta).
- Para auditar o que roda na prática, compare o código com o comportamento do `.exe` e monitore as conexões de rede.

> O código é publicado para **transparência e auditoria**. O [EULA](LICENSE.txt) continua valendo: proibido uso comercial, modificação/redistribuição sem autorização, cheats ou burla de segurança.

---

## 📄 Licença

O uso do launcher é regido pelo **EULA** em [LICENSE.txt](LICENSE.txt). Resumo:

- Projeto **não oficial** da comunidade, feito por **@LP77.BR**.
- Código do launcher pertence a **@LP77.BR**; todos os assets, marcas e conteúdo de **Taele Online** pertencem à **Donofres Studio**.
- **Sem afiliação, endosso ou parceria** com a Donofres Studio.
- Uso pessoal e gratuito. Proibido uso comercial, modificação/engenharia reversa sem autorização, cheats ou burla de segurança.
- Fornecido **"como está"**, sem garantias. O desenvolvedor não se responsabiliza por perdas de dados, banimentos, danos indiretos, quebras por atualizações do jogo ou falhas de conexão/servidor.
- Projeto provisório: o suporte é limitado e pode ser encerrado a qualquer momento (por exemplo, após o lançamento oficial do jogo na Steam).

Ao instalar ou usar, você concorda com esses termos. Caso não concorde, desinstale imediatamente.

---

## 👤 Créditos

- **Launcher:** [@LP77.BR](https://www.tiktok.com/@lp77.br) — TikTok
- **Jogo Taele Online:** Donofres Studio — [taele.online](https://taele.online/)
- **Tecnologia:** [Tauri v2](https://tauri.app/) + WebView2 (Microsoft)

> Taele Online e todas as marcas relacionadas são propriedade de Donofres Studio. Este repositório distribui apenas o launcher comunitário.
