Feature: lockstep

  When two runs of the machine are called equal.

  @KL-01 @build
  Scenario: Two runs are called equal only when their consoles, their block requests, their disks and their stops are all the same
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Lockstep.equal_means_all_four
    Then the statement holds for every pair of runs

  @KL-02 @build
  Scenario: Two runs whose consoles, block requests, disks and stops are all the same are called equal
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Lockstep.all_four_means_equal
    Then the statement holds for every pair of runs
