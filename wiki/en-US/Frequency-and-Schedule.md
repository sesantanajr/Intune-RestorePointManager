**English** · [Português (Brasil)](Frequencia-e-Agendamento)

# Frequency and schedule

![Frequency examples](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/schedule-examples-en.png)

The scheduled task checks **5 minutes after startup and every 15 minutes**. At each check the engine compares the policy with `LastSatisfied`, the last time the schedule was met (a restore point created, or skipped because a recent one existed). All times are the **device's local time**.

| Frequency | Due when | Example |
| --- | --- | --- |
| Every N hours (1) | At least N hours (minus a 5-minute tolerance) since the last one | `IntervalHours = 6` → about 4 per day while the device is on |
| Daily (2) | The most recent *Time of day* has passed and nothing was created since then | `12:00` → one per day, at the first check after noon |
| Weekly (3) | The most recent *Day of the week* + *Time of day* has passed | Monday `08:00` → one per week |
| Monthly (4) | The most recent *Day of the month* + *Time of day* has passed | Day 31 → 31st, or the last day in shorter months |
| At every startup (5) | The device booted after the last one | One after each restart or full boot |

*Also create at every startup* adds the startup rule to any frequency.

## Catch-up

If the device is off or asleep at the scheduled time, the restore point is created at the **first check after it comes back** (5 minutes after startup or the next 15-minute check). Only **one** restore point is created, however many slots were missed.

## First run

Right after the install, the first check creates a restore point (reason `FirstRun`), so you can confirm the deployment immediately. On a daily schedule installed in the morning, the 12:00 slot of the same day creates a second one; from then on it follows the schedule.

## Precision

* Up to 15 minutes late (the check interval), plus the time the device takes to wake.
* The Windows 24-hour limit between restore points is lifted only for the engine's own call, so intervals shorter than 24 hours work. See [Architecture](Architecture#the-windows-24-hour-limit).
* **Fast Startup**: *Shut down* with Fast Startup on resumes a hibernated kernel and is not a new boot. *At every startup* counts restarts and full boots only.
* Changing the clock backwards does not block the schedule: a `LastSatisfied` in the future is ignored.

## Choosing a frequency

| Goal | Suggestion |
| --- | --- |
| Standard office devices | Daily at 12:00, retention 10 |
| Change-heavy devices (IT, developers) | Every 6 hours, retention 20, skip if recent 60 min |
| Before monthly patching | Monthly, day 7, retention 3 |
| Kiosks and shared devices | At every startup, retention 5 |

More in [Reference profiles](Reference-Profiles).
