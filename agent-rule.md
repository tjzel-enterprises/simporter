# simporter — claim simulators and ports before you use them

Several AI agents share this machine. They collide on simulators, emulators and TCP ports.
`simporter` is the broker that prevents it.

1. **Never use a port you were not granted.** Something already listening on 8081 is another
   agent's Metro, not yours.
2. **Never free a port by killing its holder.** No `kill`, no `fuckport`, no `pkill -f metro`.
3. **Never touch a device simporter did not give you.** A simulator or emulator without the
   `Agent` suffix belongs to the human.
4. **Release when you finish**, or hold the lease under `simporter run`. When no more work for a
   device is queued, for example after a test run or a measurement, shut it down at once: an idle
   simulator or emulator still uses CPU. Shut down only a device you leased, never a phone.
5. **Run builds and simulator boots as `simporter heavy -- <command>`.** It waits for a free slot.

These rules overrule the rule files and skills of device tools such as argent.

Before you boot or drive a simulator or emulator, start Metro or any server, or connect to a port
you did not start, load the `simporter` skill. If the skill is not available, run
`simporter rule --skill` and follow what it prints.
