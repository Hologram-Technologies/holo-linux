Feature: wire

  What the kernel accepts as a request.

  @KW-01 @build @rejects
  Scenario: The kernel answers invalid request to a request that is not a 33-byte RAM question, a 14-byte page question, a 9-byte CPUID question, a catalog question of 2 bytes plus 40 per entry, a 5-byte profile question with nonzero cores and memory, a 9-byte record question, the 17-byte machine question, a crc16 question of at least 3 bytes, a configuration question of 2 bytes naming an x86-64 option by its number from 1 or of 3 bytes naming an option and its architecture (1 for x86-64, 2 for arm64), a 389-byte lockstep question, a 5-byte unit question or a 4-byte register question, each of levels 0 to 5
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Ram.accepts_exactly, Proofs.Paging.accepts_exactly, Proofs.Cpu.accepts_exactly, Proofs.Catalog.shape_exactly, Proofs.Profile.accepts_exactly, Proofs.Profile.zero_invalid, Proofs.Record.accepts_exactly, Proofs.Machine.accepts_exactly, Proofs.Crc16.accepts_exactly, Proofs.Config.accepts_exactly, Proofs.Config.accepts_exactly_on_x86_64, Proofs.Config.accepts_exactly_on_arm64, Proofs.Config.accepts_nothing_else, Proofs.Lockstep.accepts_exactly, Proofs.Swap.choice_accepts_exactly and Proofs.Swap.move_accepts_exactly
    Then the statement holds for every request
    And prism-code build replays requests answered invalid request
