# Hardware compatibility policy

## Current position
Lumina does not currently publish a supported-hardware list. No hardware compatibility claim should be inferred from the architecture roadmap.

## Planned validation
Hardware support will be evaluated by device class and exact device identifiers where possible:
- CPU and firmware boot path.
- Memory map and interrupt controller.
- Storage controllers and NVMe devices.
- Graphics adapters and display outputs.
- Wired and wireless network adapters.
- Input devices, audio and power management.

## Support levels
The project may later use explicit levels such as:
- **Tested:** validated by repeatable automated or documented manual tests.
- **Working:** known to function, but with incomplete validation.
- **Experimental:** partial support with known limitations.
- **Unsupported:** not implemented or known not to work.

These labels are proposed and are not yet a formal certification scheme.

## Reporting
Hardware reports should include vendor, model, revision, firmware version, relevant device IDs, test environment and logs. Remove serial numbers and other personal identifiers before publishing logs.
