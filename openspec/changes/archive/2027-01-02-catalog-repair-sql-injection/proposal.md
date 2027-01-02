# SQL Injection Through Schema Names During Catalog Repair

## Why
Repairing a damaged catalog reads the names of its tables, columns, and indexes from the file and
puts them into SQL statements. A catalog that somebody crafted can contain an index whose name has a
double quote in it. The name closes the quoting, and the rest of it is compiled and run as SQL on a
read-write connection (CWE-89, issue #397).

## What Changes
- Every name from the schema of a catalog goes into a statement only as a quoted name, with the
  double quotes inside it doubled, so that none of it can be compiled as SQL
- A test repairs a catalog with a crafted index name and proves that no injected SQL runs

## Impact
- Specs: `library`
- Code: `lumenark-catalog` (`repair.rs`)
- Dependencies: none
