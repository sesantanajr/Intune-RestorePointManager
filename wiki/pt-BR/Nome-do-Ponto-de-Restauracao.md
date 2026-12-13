[English](Restore-Point-Name) · **Português (Brasil)**

# Nome do ponto de restauração

O nome é montado a partir do **Modelo do nome** da política [Nome do ponto de restauração](Referencia-das-Politicas#2-nome-do-ponto-de-restauração) no momento em que o ponto é criado, na hora local do dispositivo.

## Marcadores

| Marcador | Equivalente em inglês | Valor |
| --- | --- | --- |
| `{DATA}` | `{DATE}` | Data atual no **Formato da data** |
| `{HORA}` | `{TIME}` | Hora atual no **Formato da hora** |
| `{COMPUTADOR}` | `{COMPUTER}` | Nome do dispositivo (`%COMPUTERNAME%`) |

Os marcadores não diferenciam maiúsculas (`{data}` funciona). Qualquer outro texto fica como está.

Se o modelo **não** tiver marcador de data nem de hora, o motor acrescenta a data e a hora no fim. Um modelo como `Antes da manutenção` vira `Antes da manutenção 12/12/2026 12:00`. Assim todo nome fica único e legível na lista de restauração.

## Formatos de data e hora

Os formatos são strings de formato personalizado de data e hora do .NET, aplicadas com a **cultura invariável**: nomes de mês e dia saem em inglês, e `/` e `:` ficam literais, qualquer que seja o idioma do Windows.

| Código | Significado | Exemplo |
| --- | --- | --- |
| `yyyy` / `yy` | Ano | 2026 / 26 |
| `MM` / `M` | Número do mês | 03 / 3 |
| `MMM` | Nome curto do mês (inglês) | Mar |
| `dd` / `d` | Dia | 05 / 5 |
| `HH` / `H` | Hora, 24 h | 09 / 9 |
| `hh` + `tt` | Hora, 12 h + AM/PM | 09 PM |
| `mm` | Minutos | 30 |
| `ss` | Segundos | 07 |
| `'texto'` | Texto literal | `HH'h'mm` → 14h30 |

Atenção: `MM` é o mês e `mm` são os minutos. Um formato inválido volta ao padrão (`yyyy-MM-dd` ou `HH:mm`) com aviso no log.

## Exemplos

| Modelo do nome | Formato da data | Formato da hora | Resultado |
| --- | --- | --- | --- |
| `Intune - {DATA} {HORA}` | `dd/MM/yyyy` | `HH:mm` | `Intune - 12/12/2026 12:00` |
| `Intune - {DATE} {TIME}` | `yyyy-MM-dd` | `HH:mm` | `Intune - 2026-12-12 12:00` |
| `TI {COMPUTADOR} {DATA} {HORA}` | `dd-MM-yy` | `HH'h'mm` | `TI PC-0042 12-12-26 12h00` |
| `Antes da manutenção` | `dd/MM/yyyy` | `HH:mm` | `Antes da manutenção 12/12/2026 12:00` |

## Limites

* Modelo com até 200 caracteres; formatos de data e hora com até 40.
* O nome final é cortado em 200 caracteres, caracteres de controle são removidos e espaços repetidos viram um só.
* O Windows mostra a descrição; ela não precisa ser única, mas data e hora facilitam escolher o ponto certo no `rstrui.exe`.

![Nome do ponto no Intune](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)
