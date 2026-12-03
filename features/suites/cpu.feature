Feature: cpu

  What the x86-64 core answers to CPUID, and which features it advertises and implements.

  @KC-01 @build
  Scenario: Every feature bit the core advertises in CPUID leaf 1 ECX and EDX, leaf 7 subleaf 0 EBX and EDX, and leaf 0x80000001 ECX and EDX is a feature its decoder implements
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Cpu.advertised_within_implemented and Proofs.Cpu.feature_registers_advertised
    Then the statement holds for every subleaf

  @KC-02 @build
  Scenario: The core does not yet implement the x86-64-v2 baseline: SSE3, SSSE3, SSE4.1 and SSE4.2 are absent from its implemented leaf 1 ECX features
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Cpu.v2_baseline_absent
    Then the statement holds

  @KC-03 @build
  Scenario: The kernel answers a 9-byte CPUID question with the core's EAX, EBX, ECX and EDX for that leaf and subleaf, all zero for an unknown leaf and for leaf 7 with a nonzero subleaf
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Cpu.accepts_exactly, Proofs.Cpu.leaf7_subleaf_zeroes and Proofs.Cpu.unknown_leaf_zeroes
    Then the statement holds for every leaf and subleaf
    And prism-code build replays CPUID questions answered with cpuid and four decimal registers

  @KC-04 @open
  Scenario: The core's Rust CPUID answers match the model for every leaf and subleaf
    Given the core's cpuid in hologram crates/hologram-emulator/src/emulator/x64.rs
    When a test asks the core and the model the same leaves and subleaves
    Then their four registers are measured equal, and today they differ at leaf 7 with a nonzero subleaf
