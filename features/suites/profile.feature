Feature: profile

  How much of the visitor's machine a Linux guest may use, from the cores and memory the browser reports.

  @KF-01 @build
  Scenario: The guest RAM the kernel answers to a profile question is a multiple of 256 MiB, at most half the device memory, at most 3072 MiB and at least 512 MiB
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Profile.ram_aligned, Proofs.Profile.ram_capped, Proofs.Profile.ram_floor and Proofs.Profile.ram_within_half
    Then the statement holds for every device memory
    And prism-code build replays profile questions answered profile 3072 7, profile 2048 3, profile 1024 1, profile 512 1 and profile 768 8

  @KF-02 @build
  Scenario: The memory map an answered guest RAM gives, that RAM as low RAM and no high RAM, is one the kernel accepts as valid
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Profile.map_valid
    Then the statement holds for every profile question

  @KF-03 @build
  Scenario: The kernel answers 1 to 8 workers, and fewer workers than cores whenever there are at least 2 cores
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Profile.workers_below_cores and Proofs.Profile.workers_bounds
    Then the statement holds for every count of cores

  @KF-04 @build @rejects
  Scenario: Once cores and memory are nonzero, the kernel answers not enough memory to a profile question exactly when half the device memory is below 512 MiB
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Profile.refusal_exactly
    Then the statement holds for every nonzero count of cores and device memory
    And prism-code build replays a profile question answered not enough memory
