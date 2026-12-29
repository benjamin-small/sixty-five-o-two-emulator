# Spec Delta

## REMOVED Requirements

### Requirement: Report unsupported hardware
**Reason**: Sound was the only thing left to report, and it now works.
**Migration**: Take out anything that reads `c64.unsupported`.

### Requirement: Only sound is missing
**Reason**: Sound now works.
**Migration**: `missingHardware()` in JavaScript stays, and returns an empty list.
