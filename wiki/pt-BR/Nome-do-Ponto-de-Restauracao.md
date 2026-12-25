[English](Restore-Point-Name) · **Português (Brasil)**

# Nome do ponto de restauração

A [política do nome](Referencia-das-Politicas#nome-do-ponto-de-restauração) tem um modelo. O motor o preenche quando cria o ponto, com o horário local do dispositivo.

## Marcadores

| Marcador | Também | Vira |
| --- | --- | --- |
| `{DATA}` | `{DATE}` | A data, no *Formato da data* |
| `{HORA}` | `{TIME}` | A hora, no *Formato da hora* |
| `{COMPUTADOR}` | `{COMPUTER}` | O nome do dispositivo |
| `{BUILD}` | | O build do Windows, como `26100.4061` (versão 2.0 ou posterior) |

Maiúsculas e minúsculas são iguais. Qualquer outro texto fica como está.

Um modelo sem data e sem hora recebe as duas no final, para que cada nome seja único: `Antes da manutenção` vira `Antes da manutenção 2026-12-24 12:00`.

## Formatos de data e hora

São os formatos personalizados do .NET. Os nomes de meses e dias são em inglês, e `/` e `:` ficam como foram digitados, em qualquer idioma do Windows.

| Código | Significado | Exemplo |
| --- | --- | --- |
| `yyyy`, `yy` | Ano | 2026, 26 |
| `MM`, `M` | Mês | 03, 3 |
| `MMM`, `MMMM` | Nome do mês | Mar, March |
| `dd`, `d` | Dia | 05, 5 |
| `ddd`, `dddd` | Dia da semana | Thu, Thursday |
| `HH`, `H` | Hora, de 0 a 23 | 09, 9 |
| `hh`, `h` com `tt` | Hora, de 1 a 12, com AM ou PM | 09 PM |
| `mm` | Minutos | 30 |
| `ss` | Segundos | 07 |
| `'texto'` | Texto | `HH'h'mm` dá 14h30 |

`MM` é o mês e `mm` são os minutos. Um formato inválido é trocado pelo padrão, e o [`status`](Linha-de-Comando#status) mostra um aviso.

## Exemplos

| Modelo do nome | Formato da data | Formato da hora | Resultado |
| --- | --- | --- | --- |
| `Intune - {DATA} {HORA}` | `dd/MM/yyyy` | `HH:mm` | `Intune - 24/12/2026 12:00` |
| `Intune - {DATA} {HORA}` | `yyyy-MM-dd` | `HH:mm` | `Intune - 2026-12-24 12:00` |
| `{COMPUTADOR} {BUILD} {DATA} {HORA}` | `dd-MMM-yy` | `HH:mm` | `PC-0042 26100.4061 24-Dec-26 12:00` |
| `Antes da manutenção` | `dd/MM/yyyy` | `HH'h'mm` | `Antes da manutenção 24/12/2026 12h00` |

Um ponto [sob demanda](Referencia-das-Politicas#criar-um-ponto-de-restauração-agora-sob-demanda) também leva o identificador: `Intune - 24/12/2026 15:10 [CHG-1042]`.

## Mantenha a hora no nome

Quando o motor perde o rastro dos próprios pontos, por exemplo porque alguém voltou para um deles, ele os encontra de novo pelo nome. Para isso o nome precisa ter a hora e os minutos. Só com a data, como em `{COMPUTADOR} {DATA}`, qualquer pessoa poderia ter digitado o mesmo nome, então o motor não mexe nesses pontos. Eles ficam até o Windows apagá-los, e depois de uma criação interrompida o dispositivo ganha mais um. Veja [quais pontos são dele](Arquitetura#quais-pontos-são-dele).

## Limites

- Modelo: 200 caracteres. Formatos de data e de hora: 40 caracteres cada.
- Um resultado com mais de 200 caracteres é cortado. Caracteres invisíveis são removidos e espaços repetidos viram um só.
