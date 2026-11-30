# Meu fork do trofeo-lcd-rs

Base: **v3.2.0** do autor (haven80/trofeo-lcd-rs). Licença deste fork: **AGPL-3.0** (por causa do
código do Discord, que vem do Overlayed). O projeto original é GPL-3.0-or-later.

## Como o fork está montado (padronizado em 30/11/2026)

```
custom = 3.2.0 do autor (origin/main)
       + as 5 branches de PR oferecidas ao autor (mesmo código dos PRs)
       + os extras que são só deste fork
```

| Parte | Onde está | Situação |
|---|---|---|
| Opções de desempenho | `src/main.rs` (pequeno), `schema.rs` | PR `pr/performance-settings` |
| Cards Spectrum L/R/MIX/MIX 2 | `src/audio_devices.rs`, `src/audio_cards.rs`, `src/cards_spectrum.rs`, `src/tiles/dash/spectrum_cards.rs` + ganchos | PR `pr/cards-spectrum` |
| Card DRIVES | `src/tiles/dash/drives.rs` + ganchos | PR `pr/drives-card` |
| Barras por thread na CPU (`cards_cpu_threads`) | `src/tiles/dash/cpu_threads.rs` + ganchos | PR `pr/cpu-threads` |
| `cards_history_contrast` | `src/tiles/dash.rs` (poucas linhas) | PR `pr/history-contrast` |
| **Só do fork:** card Discord | `src/discord.rs`, `src/tiles/dash/discord_card.rs` | AGPL, nunca vai para o autor |
| **Só do fork:** GPU com hotspot nos Cards, título DRIVERS, nomes `drivers`/`discord` | `src/tiles/dash/fork.rs` | |
| **Só do fork:** FPS ativo 25, sem janela de console | `src/main.rs` (2 linhas marcadas `(fork)`) | |
| **Só do fork:** licença, avisos, instalador | `Cargo.toml`, `LICENSE`, `NOTICE.md`, `THIRD_PARTY_NOTICES.md`, `README.md`, `instalar_e_rodar.*` | |

Os ganchos do fork nos arquivos do autor estão marcados com `(fork)`.

Ver tudo o que é meu: `git diff --stat origin/main custom`

## Configuração (`target\release\trofeo.conf`)

Para manter o comportamento de antes da padronização:

```
cards_cpu_threads = true          # barras por thread no card CPU
performance_spectrum_fps = 30     # Spectrum recalculado até 30x por segundo
spectrum_auto_gain = false        # Spectrum principal com escala fixa (opção do próprio autor)
```

Cópia de antes da padronização: `target\release\trofeo.conf.antes-padronizacao`.

## Quando o autor lançar uma versão nova (ex.: v3.3.0)

Não copie arquivos por cima: os ganchos ficam dentro dos arquivos do autor e se perderiam.
Use o merge, na pasta `trofeo_git` (branch `custom`):

    git status                      (tem que estar limpo; senão: git add -A && git commit -m "...")
    git tag antes-3.3.0
    git fetch origin --tags
    git merge v3.3.0                (resolver só os conflitos, git add, git commit)

Compilar com `instalar_e_rodar.bat`. Depois, em `fonte_upstream`: `git merge --ff-only v3.3.0`.

Se o autor aceitou algum PR, aquela parte passa a vir do código dele e o conflito some (ou é
trivial: fique com a versão dele). Com o tempo, o fork fica só com os extras.

## Pastas

- `trofeo_git`: este fork (branch `custom`). Usar no dia a dia.
- `trofeo_pr`: as branches de PR para o autor (mesmo repositório). Textos em `..\PRs_para_o_autor.md`.
- `fonte_upstream`: o código do autor, só para consulta.
- `pr_target`: compilação das branches de PR (pode apagar).
- Versões anteriores: branch `custom-antigo`, marcas `antes-reorganizacao` e `antes-padronizacao`.

## Testes

`cargo test --release`: todos passam. Para ver os cards sem o painel:
`TROFEO_DUMP_DIR=<pasta> cargo test --release dump_cards_preview` (gera `cards_preview.png` e `discord_card.png`).

## Regras para evitar conflitos

Código novo em arquivo novo, com só uma linha de ligação nos arquivos do autor (marcada `(fork)`);
não reescrever funções dele; não reformatar nem renomear; um commit por funcionalidade.
