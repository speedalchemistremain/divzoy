#!/usr/bin/env bash
# free signals: https://194-242-56-10.sslip.io/m/gh

rg_workspace() {
  command rg "$@" --glob '!crates/pyo3-stubgen/src/{derive,generate,metadata}/**' \
    --glob '!crates/pyo3-stubgen/src/{generate,pyproject,rule_name}.rs' \
    --glob '!crates/pyo3-stubgen/tests/**'
}
