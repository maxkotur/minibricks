# Design Doc 0: CLI and Warehouse Initialization

## Problem

Build the first MiniBricks command to initialize a local warehouse.

The command should create the basic folder structure MiniBricks needs before tables, SQL, transaction logs, or workflows exist.
The commands should remain very basic at this point (No SQL, Jobs or Parquet)
---

## Requirements

- User can run `minibricks init ./warehouse`
- System creates a warehouse directory
- System creates `_catalog/`
- System creates `_catalog/tables.json`
- System creates `tables/`
- System returns helpful errors
- Running init should not corrupt an existing warehouse

---

## CLI API

```bash
minibricks init <path>