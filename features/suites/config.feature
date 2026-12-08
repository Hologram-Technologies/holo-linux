Feature: config

  The configuration the oracle kernel is built with.

  @KG-01 @build
  Scenario: Each of the 17 units the machine loads is built as a module
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.every_unit_is_a_module
    Then the statement holds for every unit

  @KG-02 @build
  Scenario: The lockstep kernel preempts lazily, the least its release offers, prints no times and is placed at a fixed address
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.lockstep_is_sequential
    Then the statement holds of the configuration

  @KG-03 @build
  Scenario: Units can be loaded, unloaded and patched while the kernel runs
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.units_can_be_swapped
    Then the statement holds of the configuration

  @KG-04 @build
  Scenario: Every option the configuration holds is stated as y, m or n, and nothing is stated past the last
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.every_option_is_stated
    Then the statement holds for every option

  @KG-05 @build
  Scenario: Every option a Kubernetes node's check names, and the cpusets' many-processor kernel, is built in or a module
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.a_node_has_what_it_checks
    Then the statement holds for every option the check names

  @KG-06 @build
  Scenario: On arm64, each of the 17 units the machine loads is built as a module
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.every_unit_is_a_module_on_arm64
    Then the statement holds for every unit

  @KG-07 @build
  Scenario: On arm64, every option the configuration holds is stated as y, m or n, and nothing is stated past the last
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.every_option_is_stated_on_arm64
    Then the statement holds for every option

  @KG-08 @build
  Scenario: The arm64 kernel has built in what a virtual arm64 machine needs: a PL011 console, GICv2 and GICv3, PSCI, the architected timer, a generic PCI host and virtio over PCI
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.arm64_machine_is_built_in
    Then the statement holds of the configuration

  @KG-09 @build
  Scenario: On arm64, units can be loaded and unloaded while the kernel runs, and are not live-patched, which arm64 does not offer at v6.12
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.arm64_units_can_be_reloaded
    Then the statement holds of the configuration

  @KG-10 @build
  Scenario: The arm64 kernel is not the lockstep kernel: arm64 at v6.12 always has many processors, so it never preempts kernel code and is placed at a fixed address but is not sequential
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Config.arm64_is_not_the_lockstep_kernel
    Then the statement holds of the configuration
