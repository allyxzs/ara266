<p align="center"><img src="assets/demo.gif" alt="Demonstração do ARA 266" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 266" width="96"></p>

# ARA 266 · Hortas Comunitárias

> Quem planta junto, colhe junto — e divide justo.

Agente local e privado para hortas comunitárias: acompanha canteiros e ciclos de cultivo, monta a escala de rega em rodízio justo entre voluntários, alerta colheitas próximas e divide a colheita proporcionalmente às horas de trabalho de cada pessoa.

## O que faz

- **Grade de canteiros**: cultura, área, progresso do ciclo e dias para a colheita.
- **Escala de rega**: rodízio seg→dom entre voluntários, com litros por dia.
- **Colheita dividida**: kg proporcionais às horas, somando exatamente o total esperado.
- **Alertas**: canteiros prontos ou a até 7 dias da colheita.

## Demonstração (saída real, determinística e offline)

```text
ARA 266 · Hortas Comunitárias — plantio coletivo (referência 2026-12-16)
  🌱 A1 alface — 80% do ciclo, colheita próxima (7 dias p/ colheita)
  🌱 A2 tomate — 65% do ciclo, crescendo (28 dias p/ colheita)
  🌱 B1 cenoura — 100% do ciclo, pronto p/ colher (0 dias p/ colheita)
  🌱 B2 couve — 36.36% do ciclo, crescendo (35 dias p/ colheita)
  🌱 C1 feijão-vagem — 66.67% do ciclo, crescendo (20 dias p/ colheita)
  🌱 C2 ervas (manjericão) — 37.5% do ciclo, crescendo (25 dias p/ colheita)
  área total 35 m² · água 350 L/semana · colheita esperada 143 kg
  escala de rega: seg=Marina (fictícia) · ter=Rui (fictício) · qua=Lia (fictícia) · qui=Tomás (fictício) · sex=Marina (fictícia) · sáb=Rui (fictício) · dom=Lia (fictícia)
  colheita dividida (proporcional às horas):
    · Marina (fictícia) — 10h → 51.07 kg
    · Rui (fictício) — 6h → 30.64 kg
    · Lia (fictícia) — 8h → 40.86 kg
    · Tomás (fictício) — 4h → 20.43 kg
  ⚠ A1 (alface) — colheita próxima
  ⚠ B1 (cenoura) — pronto p/ colher
  observação (mascarada): mutirão sábado 8h; token: ••••
```

<p align="center"><img src="assets/print.png" alt="Interface do ARA 266" width="820"></p>

<p align="center"><img src="assets/grafico.svg" alt="Gráfico gerado pelo ARA 266" width="720"></p>

## Como rodar

```bash
./bin/ara266 demo        # demonstração offline com dados fictícios
./bin/ara266 serve       # interface em http://127.0.0.1:2660
make test                  # testes
make check                 # testes + gráfico byte a byte + exemplo
```

## API local (só 127.0.0.1:2660)

- `GET /api/health` → `{"ok":true,"agente":"ara266","porta":2660}`
- `GET /api/demo` → plano da horta de demonstração
- `POST /api/planejar` → corpo JSON como `exemplo/horta.json`
- CLI: `./bin/ara266 planejar exemplo/horta.json`

## Privacidade

Local e privado: roda só na sua máquina, sem rede externa, sem CDN, sem
telemetria e sem dependências além da biblioteca padrão. Comunicação externa
só aconteceria com endereço/credencial que você mesmo indicar — por padrão
tudo é simulação local determinística, e segredos que aparecerem na entrada
são mascarados na saída, nunca ecoados por inteiro.

> Ressalva: ciclos e rendimentos são estimativas informadas na entrada; ajuste às condições reais da sua horta.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
