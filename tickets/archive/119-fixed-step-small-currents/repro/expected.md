# Expected values for `endstufe/e02_offen_24v.cir`

LoHuWiKa `dev` `8bc87d7` with `--fixed-step` (trapezoid) and ngspice 45, Linux
container, 2026-12-11. R3: large values within 0.3 % of the LoHuWiKa column.

| Value | LoHuWiKa | ngspice | Kind |
|---|---|---|---|
| vin_avg | 23.983 | 23.983 | large |
| vm_avg | 22.808 | 22.807 | large |
| vm_pp | 0.00048749 | 0.00049109 | large |
| vin_pp | 3.4536e-06 | 3.4515e-06 | large |
| nfault_min | 3.2997 | 3.2997 | large |
| ipsu_avg | 0.19836 | 0.19836 | large |
| ipropi_adc_avg | 0.010232 | 0.00083894 | small (R2) |
| ipropi_adc_pp | 0.00051845 | 0.00010535 | small |
| iout_rms | 0.0029926 | 0.0014842 | small (R2) |
| iout_max | 0.040787 | 0.06076 | small |
| vipropi_max | 0.32308 | 0.48491 | small |
