Feature: ram

  Which guest-physical accesses are RAM, and where each lives in host memory.

  @KR-01 @build
  Scenario: An access the kernel calls RAM has a positive length, and its host offset plus its length never exceeds the guest RAM
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Ram.host_within and Proofs.Ram.positive_length
    Then the statement holds for every request

  @KR-02 @build
  Scenario: Low RAM keeps its guest address as its host offset, and no low access overlaps a high access in host memory
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Ram.low_identity and Proofs.Ram.regions_disjoint
    Then the statement holds for every request

  @KR-03 @build
  Scenario: No address from the end of low RAM up to 4 GiB is ever RAM
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Ram.hole_refused
    Then the statement holds for every request

  @KR-04 @build @rejects
  Scenario: The kernel answers invalid memory map unless low RAM is 1 byte to 3 GiB and high RAM is at most 60 GiB
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Ram.map_valid_decides
    Then the statement holds for every request
    And prism-code build replays requests answered invalid memory map
