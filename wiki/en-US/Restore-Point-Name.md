**English** · [Português (Brasil)](Nome-do-Ponto-de-Restauracao)

# Restore point name

The name is built from the **Name template** of the [Restore point name](Policy-Reference#2-restore-point-name) policy at the moment the restore point is created, in the device's local time.

## Placeholders

| Placeholder | Portuguese alias | Value |
| --- | --- | --- |
| `{DATE}` | `{DATA}` | Current date in **Date format** |
| `{TIME}` | `{HORA}` | Current time in **Time format** |
| `{COMPUTER}` | `{COMPUTADOR}` | Device name (`%COMPUTERNAME%`) |

Placeholders are case-insensitive (`{date}` works). Any other text is kept as is.

If the template contains **neither** a date nor a time placeholder, the engine appends the date and the time at the end. A template like `Before maintenance` therefore becomes `Before maintenance 2026-12-12 12:00`. This keeps every name unique and readable in the restore list.

## Date and time formats

Formats are .NET custom date and time format strings, applied with the **invariant culture**: month and day names are in English and `/` and `:` are kept literally, whatever the Windows language.

| Code | Meaning | Example |
| --- | --- | --- |
| `yyyy` / `yy` | Year | 2026 / 26 |
| `MM` / `M` | Month number | 03 / 3 |
| `MMM` | Short month name (English) | Mar |
| `dd` / `d` | Day | 05 / 5 |
| `HH` / `H` | Hour, 24 h | 09 / 9 |
| `hh` + `tt` | Hour, 12 h + AM/PM | 09 PM |
| `mm` | Minutes | 30 |
| `ss` | Seconds | 07 |
| `'text'` | Literal text | `HH'h'mm` → 14h30 |

Note that `MM` is the month and `mm` the minutes. An invalid format falls back to the default (`yyyy-MM-dd` or `HH:mm`) with a warning in the log.

## Examples

| Name template | Date format | Time format | Result |
| --- | --- | --- | --- |
| `Intune - {DATE} {TIME}` | `yyyy-MM-dd` | `HH:mm` | `Intune - 2026-12-12 12:00` |
| `Intune - {DATA} {HORA}` | `dd/MM/yyyy` | `HH:mm` | `Intune - 12/12/2026 12:00` |
| `IT {COMPUTER} {DATE} {TIME}` | `dd-MM-yy` | `HH'h'mm` | `IT PC-0042 12-12-26 12h00` |
| `Before maintenance` | `yyyy-MM-dd` | `HH:mm` | `Before maintenance 2026-12-12 12:00` |

## Limits

* Template up to 200 characters; date and time formats up to 40.
* The final name is cut at 200 characters and control characters are removed and repeated spaces collapsed.
* Windows shows the description; it does not have to be unique, but a date and time make it easy to choose the right one in `rstrui.exe`.

![Restore point name in Intune](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/intune/08-setting-name.png)
