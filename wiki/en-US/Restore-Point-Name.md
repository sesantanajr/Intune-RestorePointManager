**English** · [Português (Brasil)](Nome-do-Ponto-de-Restauracao)

# Restore point name

The [name policy](Policy-Reference#restore-point-name) has a template. The engine fills it in when it creates the restore point, with the local time of the device.

## Placeholders

| Placeholder | Also | Becomes |
| --- | --- | --- |
| `{DATE}` | `{DATA}` | The date, in the *Date format* |
| `{TIME}` | `{HORA}` | The time, in the *Time format* |
| `{COMPUTER}` | `{COMPUTADOR}` | The name of the device |
| `{BUILD}` | | The Windows build, such as `26100.4061` (version 2.0 or later) |

Upper and lower case are the same. Any other text stays as it is.

A template without date and time gets both at the end, so that every name is unique: `Before maintenance` becomes `Before maintenance 2026-12-24 12:00`.

## Date and time formats

They are the custom formats of .NET. Names of months and days are in English, and `/` and `:` stay as typed, in every Windows language.

| Code | Meaning | Example |
| --- | --- | --- |
| `yyyy`, `yy` | Year | 2026, 26 |
| `MM`, `M` | Month | 03, 3 |
| `MMM`, `MMMM` | Name of the month | Mar, March |
| `dd`, `d` | Day | 05, 5 |
| `ddd`, `dddd` | Day of the week | Thu, Thursday |
| `HH`, `H` | Hour, 0 to 23 | 09, 9 |
| `hh`, `h` with `tt` | Hour, 1 to 12, with AM or PM | 09 PM |
| `mm` | Minutes | 30 |
| `ss` | Seconds | 07 |
| `'text'` | Text | `HH'h'mm` gives 14h30 |

`MM` is the month and `mm` are the minutes. A format that is not valid is replaced with the default, and [`status`](Command-Line#status) shows a warning.

## Examples

| Name template | Date format | Time format | Result |
| --- | --- | --- | --- |
| `Intune - {DATE} {TIME}` | `yyyy-MM-dd` | `HH:mm` | `Intune - 2026-12-24 12:00` |
| `Intune - {DATE} {TIME}` | `dd/MM/yyyy` | `HH:mm` | `Intune - 24/12/2026 12:00` |
| `{COMPUTER} {BUILD} {DATE} {TIME}` | `dd-MMM-yy` | `HH:mm` | `PC-0042 26100.4061 24-Dec-26 12:00` |
| `Before maintenance` | `yyyy-MM-dd` | `HH'h'mm` | `Before maintenance 2026-12-24 12h00` |

A restore point [on demand](Policy-Reference#create-a-restore-point-now-on-demand) also has the identifier: `Intune - 2026-12-24 15:10 [CHG-1042]`.

## Keep the time in the name

When the engine loses track of its restore points, for example because someone went back to one of them, it finds them again by their names. This needs the hour and the minutes in the name. With only the date, as in `{COMPUTER} {DATE}`, anyone could have typed the same name, so the engine leaves these restore points alone. They stay until Windows deletes them, and after an interrupted creation the device gets another one. See [which restore points are its own](Architecture#which-restore-points-are-its-own).

## Limits

- Template: 200 characters. Date and time formats: 40 characters each.
- A result longer than 200 characters is cut. Invisible characters are removed and repeated spaces become one.
