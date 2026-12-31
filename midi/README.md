# MIDI 2.0 profile: LTC.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `midi2_profiles.py` of the site building tools; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## ltc (bucket TIMING, 13)

Profile `7D 00 00 0D 01`. Resources: ResourceList, DeviceInfo, X-State, X-ParameterList, X-Blocks, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

The order is that of every control protocol of the Tap: the inputs, then the named parameters, then bare numbered controls.

### Inputs (source connected, signal state, level)

| Parameter | Kind |
|---|---|
| `inputs/ltc/tc-rN-read-N/source` | text |
| `inputs/ltc/tc-rN-read-N/state` | enum |
| `inputs/ltc/tc-rN-read-N/level_db` | number |

### Parameters

| Parameter | Kind |
|---|---|
| `ltc/N/computer/active` | bool |
| `ltc/N/offset/active` | bool |
| `ltc/N/tai/active` | bool |
| `ltc/N/utc/active` | bool |
| `ltc/29df/computer/active` | bool |
| `ltc/29df/offset/active` | bool |
| `ltc/29df/utc/active` | bool |
| `ltc/59df/computer/active` | bool |
| `ltc/59df/offset/active` | bool |
| `ltc/59df/utc/active` | bool |
| `ltc/subcarrier/level` | number |
| `ltc/subcarrier/on` | bool |

An input reads `null` when nothing is connected, `connected` when the Tap does not measure it, `silent` or `active` when it does. A level is given only while the state is `active`.
