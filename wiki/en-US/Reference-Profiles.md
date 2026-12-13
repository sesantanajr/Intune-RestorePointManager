**English** · [Português (Brasil)](Perfis-de-Referencia)

# Reference profiles

Tested combinations. Unlisted settings stay at their defaults. *System Protection* is enabled with 10 % in all of them.

## Standard: daily at noon

| Setting | Value |
| --- | --- |
| Name | `Intune - {DATE} {TIME}`, `yyyy-MM-dd`, `HH:mm` |
| Frequency | Daily, `12:00` |
| Retention | 10 |
| Conditions | Not on battery; skip if recent 60 min |

About 10 days of history, one per working day. A good default for office devices. This is the profile used in the [step-by-step manual](Intune-Deployment-Step-by-Step).

## Laptops that travel

| Setting | Value |
| --- | --- |
| Frequency | Daily, `10:00`, also at every startup |
| Retention | 7 |
| Conditions | Not on battery; skip if recent 240 min |

Restarts after a trip also produce a restore point; the 4-hour skip avoids several in a row.

## Change-heavy devices (IT, developers, labs)

| Setting | Value |
| --- | --- |
| Name | `IT {COMPUTER} {DATE} {TIME}` |
| Frequency | Every 6 hours |
| Retention | 20 |
| System Protection | 15 % |
| Conditions | Skip if recent 60 min |

## Monthly, before patching

| Setting | Value |
| --- | --- |
| Name | `Before patching {DATE}` |
| Frequency | Monthly, day 7, `08:00` (Patch Tuesday, the second Tuesday, always falls between the 8th and the 14th) |
| Retention | 3 |

## Kiosks and shared devices

| Setting | Value |
| --- | --- |
| Frequency | At every startup |
| Retention | 5 |
| Conditions | Skip if recent 720 min |

## Rollout

1. Pilot group (2-5 devices) for a few days: check [Verifying a device](Verifying-a-Device).
2. A ring of about 10 % of the fleet for a week: watch disk space and the Remediations output.
3. Everyone.
