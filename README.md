<p align="center"><img src="assets/demo.gif" alt="ARA 213 em ação: fila de casos e balança de severidade inclinando" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 213" width="120"></p>

# ARA 213 · Moderação Justa

**Regras, conflitos e segurança em comunidades — triagem explicável, decisão sempre humana.**

O ARA 213 organiza a fila de moderação de uma comunidade: cada caso recebe uma
pontuação transparente (severidade da regra + reincidência + denúncias − contexto
atenuante), entra numa faixa de encaminhamento com prazo sugerido e a conta aparece
parcela a parcela, para qualquer pessoa conferir. Roda 100% local, em Rust só com a
biblioteca padrão (zero crates), sem rede externa e sem telemetria.

> ⚖️ **Ressalva honesta:** a pontuação é uma *sugestão de triagem*, não um veredito.
> Nenhuma sanção é automática (`"acao_automatica": false` em toda saída) e a decisão
> final é sempre de uma pessoa moderadora, com contexto, conversa e direito a recurso.
> Moderação envolve pessoas e nuances que número nenhum captura sozinho.

## O que faz

- **Fila priorizada** — casos ordenados por pontuação, com desempate estável pelo id.
- **Conta explicável** — cada parcela (severidade × 12, reincidência com teto,
  denúncias com teto, atenuante −15) aparece no resultado.
- **Quatro faixas** — `arquivar` (0–24, 72h), `advertencia` (25–49, 48h),
  `suspensao` (50–74, 24h, sempre "sugerir e confirmar") e `escalonar` (75–100, 4h,
  revisão humana urgente, ex.: risco à segurança).
- **Segredos mascarados** — `token=…`, `senha=…`, `Bearer …` na descrição viram `••••`
  antes de qualquer saída.
- **UI própria** — preto com vermelho neon pontual, fila de casos clicável e uma
  balança de severidade que inclina conforme o caso selecionado; pílulas filtram por faixa.

<p align="center"><img src="assets/print.png" alt="Interface do ARA 213: fila de casos e balança" width="820"></p>

## Demo (saída real, determinística e offline)

```text
$ ./bin/ara213 demo
⚖️  Moderação Justa — Clube de Leitura Aurora (fictício)
6 caso(s) na fila (ordem de prioridade):

[C-03] participante-cinza · Segurança: sem expor dados pessoais de terceiros (R3) — 75 pts · faixa escalonar
    Publicou telefone de outra pessoa no tópico aberto.
    conta: severidade da regra 5 × 12 = 60; reincidência (1×, teto 4) = +6; denúncias (9, teto 10) = +9
    sugestão: Escalonar para revisão humana urgente (possível risco à segurança) · prazo 4h · decisão humana obrigatória

[C-05] participante-preto · Respeito nas conversas (R1) — 62 pts · faixa suspensao
    Ataques pessoais repetidos a dois membros, mesmo após aviso.
    conta: severidade da regra 3 × 12 = 36; reincidência (3×, teto 4) = +18; denúncias (8, teto 10) = +8
    sugestão: Sugerir suspensão temporária — confirmar com uma pessoa moderadora · prazo 24h · decisão humana obrigatória

[C-02] participante-verde · Sem spam nem autopromoção repetida (R2) — 41 pts · faixa advertencia
    Divulgou o próprio curso 6 vezes na mesma tarde.
    conta: severidade da regra 2 × 12 = 24; reincidência (2×, teto 4) = +12; denúncias (5, teto 10) = +5
    sugestão: Advertência educativa citando a regra e oferecendo conversa · prazo 48h · decisão humana obrigatória

[C-06] participante-amarelo · Sem spam nem autopromoção repetida (R2) — 25 pts · faixa advertencia
    Link de afiliado sem declarar; token=•••• vazou no print anexo.
    conta: severidade da regra 2 × 12 = 24; denúncias (1, teto 10) = +1
    sugestão: Advertência educativa citando a regra e oferecendo conversa · prazo 48h · decisão humana obrigatória

[C-04] participante-rosa · Respeito nas conversas (R1) — 24 pts · faixa arquivar
    Respondeu com ironia pesada numa discussão sobre o capítulo 8; pediu desculpas depois.
    conta: severidade da regra 3 × 12 = 36; denúncias (3, teto 10) = +3; contexto atenuante = −15
    sugestão: Arquivar com registro; sem sanção, manter histórico para contexto · prazo 72h · decisão humana obrigatória

[C-01] participante-azul · Spoilers só no canal marcado (R4) — 0 pts · faixa arquivar
    Postou o final do livro no canal geral sem aviso.
    conta: severidade da regra 1 × 12 = 12; denúncias (2, teto 10) = +2; contexto atenuante = −15
    sugestão: Arquivar com registro; sem sanção, manter histórico para contexto · prazo 72h · decisão humana obrigatória

Por faixa: arquivar=2 · advertencia=2 · suspensao=1 · escalonar=1
Ressalva: triagem é sugestão explicável; nenhuma sanção é automática e a decisão final é sempre humana.```

<p align="center"><img src="assets/grafico.svg" alt="Casos por faixa de encaminhamento" width="640"></p>

## Como rodar

Pré-requisito: Rust/cargo (nenhuma crate é baixada).

```bash
./bin/ara213 demo                       # triagem de demonstração fictícia
./bin/ara213 triar exemplo/casos.json   # suas regras + casos
./bin/ara213 grafico assets/grafico.svg # gráfico de faixas (determinístico)
./bin/ara213 serve                      # UI em http://127.0.0.1:2130
make check                              # testes + gráfico com diff + demo + exemplo
```

Formato de entrada: JSON com `comunidade`, `regras` (`id`, `titulo`, `severidade`
1–5) e `casos` (`id`, `autor`, `regra`, `descricao`, `reincidencia`, `denuncias`,
`atenuante`). Veja `exemplo/casos.json`.

## API local (só 127.0.0.1:2130)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara213","porta":2130}` |
| `GET /api/demo` | triagem da demo em JSON |
| `POST /api/triar` | corpo = JSON de regras+casos; devolve fila, faixas e ressalva |

## Testes

```bash
cargo test   # pontuação/faixas, tetos e atenuante, demo determinística,
             # mascaramento, decisão humana, erros e servidor (health/demo/POST/página)
```

## Privacidade

Tudo roda na sua máquina: servidor só em `127.0.0.1`, sem CDN, sem telemetria, sem
enviar casos para nuvem nenhuma. Nomes da demo são fictícios.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
