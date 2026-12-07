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
