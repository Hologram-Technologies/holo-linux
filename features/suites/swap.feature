Feature: swap

  Which code a machine loads for a unit, and how the register moves.

  @KS-01 @build
  Scenario: A machine runs a unit from its model as certified only when the register holds it canonical and its lockstep run agreed
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Swap.model_only_when_canonical_and_agreed
    Then the statement holds for every unit

  @KS-02 @build
  Scenario: A shared machine never runs a live, uncertified unit
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Swap.shared_machine_never_live
    Then the statement holds for every unit

  @KS-03 @build @rejects
  Scenario: The register accepts a move only to the same or a higher level, and answers level lowered otherwise
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Swap.register_only_moves_forward
    Then the statement holds for every pair of levels
    And prism-code build replays register questions answered level lowered
