# 106: names of the microcontroller parts in the library

- Ticket: 106
- Asked: 2026-12-16, DennisPockrandt
- Status: closed

## Question

Ticket 106 asks for library parts for ESP32-S3, STM32F4, STM32G0 and ATmega328P.
`library/SPEC.md` section 4.2 demands ids of the form `generic_...` and "Never a vendor part
number"; real part numbers are allowed only in `compatible`. How should these parts be named?

## Why it matters

Netlists use the id. A later change of the id breaks them.

## Options

| Option | Consequences |
|---|---|
| A: neutral ids `generic_mcu_...`, real names in `compatible` | The rule stays as it is. The id alone does not show the chip |
| B: exception for microcontrollers, id with the chip name, e.g. `generic_mcu_esp32s3` | Easy to find. SPEC 4.2 changes, vendor names appear in ids |

## Recommendation

A.

## Blocked

Part files of ticket 106 (R1).

## Can continue

Format, engine, stimulus file, measurements and report of 106.

## Answer

2026-12-17, Henry (reply to Dennis's mail, passed on by Dennis): option A. Neutral ids of the
form `generic_mcu_...`; the real names go in `compatible`; the rule in `library/SPEC.md` stays
as it is. The search in the library must also search `compatible`, so that parts are found by
their real name.
