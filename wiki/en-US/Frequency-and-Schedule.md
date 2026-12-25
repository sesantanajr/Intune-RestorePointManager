**English** · [Português (Brasil)](Frequencia-e-Agendamento)

# Frequency and schedule

![Examples of frequency](https://raw.githubusercontent.com/sesantanajr/Intune-RestorePointManager/main/docs/images/diagrams/schedule-examples-en.png)

| Frequency | When | Example |
| --- | --- | --- |
| Every N hours | N hours after the last one | 6 hours: about four a day while the device is on |
| Daily | Every day at the *Time of day* | 12:00 |
| Weekly | On the *Day of the week* at the *Time of day* | Monday at 08:00 |
| Monthly | On the *Day of the month* at the *Time of day* | Day 31: on the last day in shorter months |
| At every startup | Once after each start of Windows | Every morning, on devices that are turned off at night |

*Also create at every startup* adds the last rule to any other frequency. All times are in the local time of the device.

## The first restore point

It is created as soon as the device has the app and the policy, whatever the schedule says. This way you can see that the deployment works. From then on, the schedule applies: a device that installs the app in the morning also creates the restore point of 12:00 on that day.

## A device that was off

If the device is off or asleep at the scheduled time, the restore point is created when it comes back, and only once, no matter how many it missed. The engine does not wake devices.

After a start of Windows the engine waits 5 minutes, so that it does not slow down the sign-in.

## Exact time

The scheduled task runs every 15 minutes. When a restore point is due before the next run, the engine waits for that moment. 12:07 means 12:07.

A restore point can still be late when:

- the device is asleep or was just started;
- another installation is running. The engine waits up to 10 minutes for Windows Installer to finish;
- one of the [conditions](Policy-Reference#conditions-for-creating-restore-points) is not met;
- the last attempt failed. The engine waits 15 minutes, then 30, and up to 6 hours. A restart or a change of the policy ends the wait.

## What counts as a startup

A restart, a start after a shutdown, and also a start with **Fast Startup**, in which Windows only resumes its kernel from the disk. Waking up from sleep or hibernation does not count.

## Less than 24 hours apart

Windows ignores a new restore point when the last one is less than 24 hours old. The engine lifts this limit only while it creates its own, and then puts the original value back. So *Every N hours* works with any number of hours, and other programs do not notice. See [the 24-hour limit](Architecture#the-24-hour-limit).

## Clock changes

- Daylight saving time: the schedule follows the clock of the device. An hour that happens twice does not create two restore points.
- A clock that is moved back does not stop the schedule.
