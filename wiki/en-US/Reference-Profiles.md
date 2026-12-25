**English** · [Português (Brasil)](Perfis-de-Referencia)

# Reference profiles

Combinations to start from. In all of them, *Turn on scheduled restore points* is enabled, and so is *Turn on System Protection on the Windows drive*, with 10%. Settings that are not here stay not configured.

## Office devices

| Setting | Value |
| --- | --- |
| Frequency | Daily at 12:00 |
| Maximum number kept | 10 |
| Conditions | Not on battery; skip if there is one from the last 60 minutes |

About ten days to go back to. This is the profile of the [step-by-step manual](Intune-Deployment-Step-by-Step).

## Laptops that travel

| Setting | Value |
| --- | --- |
| Frequency | Daily at 10:00, also at every startup |
| Maximum number kept | 10 |
| Minimum free space | 10 GB |
| Conditions | Not on battery; skip if there is one from the last 240 minutes |

The four hours avoid one restore point for each start on a busy day.

## IT, developers and labs

| Setting | Value |
| --- | --- |
| Name | `{COMPUTER} {BUILD} {DATE} {TIME}` |
| Frequency | Every 6 hours |
| System Protection | 15% |
| Maximum number kept | 20 |
| Maximum age | 14 days |

## Kiosks and shared devices

| Setting | Value |
| --- | --- |
| Frequency | At every startup |
| Maximum number kept | 5 |
| Conditions | Skip if there is one from the last 720 minutes |

## Virtual desktops

| Setting | Value |
| --- | --- |
| Frequency | Daily at 01:00 |
| Spread over a period | 240 minutes |
| System Protection | 5% |
| Maximum number kept | 3 |

For persistent virtual desktops. On desktops that go back to an image at sign-out, restore points are of no use.

## Before monthly updates

| Setting | Value |
| --- | --- |
| Name | `Before updates {DATE}` |
| Frequency | Monthly, day 7, at 12:00 |
| Maximum number kept | 3 |

Microsoft publishes updates on the second Tuesday of the month, which is always between day 8 and day 14.

## Before a big change

Leave the profile as it is and fill in [Create a restore point now](Policy-Reference#create-a-restore-point-now-on-demand) with the number of the change, for example `CHG-1042`. Assign the change after the devices have created the restore point: [Remediations](Engine-Deployment-Options#remediations-report-and-repair) shows its name for each device.
