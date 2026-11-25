Feature: machine

  Which machine the app runs, named by the BLAKE3 label of its record.

  @KM-01 @build
  Scenario: The kernel names the machine it runs only in answer to a 17-byte request
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Machine.accepts_exactly
    Then the statement holds for every request length
    And prism-code build replays holospace.machine answered with the machine's label
