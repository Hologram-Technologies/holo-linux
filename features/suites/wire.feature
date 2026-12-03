Feature: wire

  What the kernel accepts as a request.

  @KW-01 @build @rejects
  Scenario: The kernel answers invalid request to a request that is not a 33-byte RAM question, a 14-byte page question, a 9-byte CPUID question, a catalog question of 2 bytes plus 40 per entry, a 5-byte profile question with nonzero cores and memory, a 9-byte record question or the 17-byte machine question
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Ram.accepts_exactly, Proofs.Paging.accepts_exactly, Proofs.Cpu.accepts_exactly, Proofs.Catalog.shape_exactly, Proofs.Profile.accepts_exactly, Proofs.Profile.zero_invalid, Proofs.Record.accepts_exactly and Proofs.Machine.accepts_exactly
    Then the statement holds for every request
    And prism-code build replays requests answered invalid request
