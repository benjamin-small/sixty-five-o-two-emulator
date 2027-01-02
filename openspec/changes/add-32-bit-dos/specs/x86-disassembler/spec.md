# Spec Delta

## ADDED Requirements

### Requirement: 32-bit code as text

The library SHALL take instructions apart as 16-bit or as 32-bit code, as an app asks, and for a running program as its segment says.

#### Scenario: One or two instructions
- **WHEN** the bytes are `B8 78 56 34 12`
- **THEN** as 32-bit code they are `MOV EAX,12345678`, and as 16-bit code they begin with `MOV AX,5678`
