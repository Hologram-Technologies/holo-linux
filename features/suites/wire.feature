Feature: wire

  What the kernel accepts as a request.

  @KW-01 @build @rejects
  Scenario: The kernel answers invalid request to a request that is not a 33-byte RAM question or a 14-byte page question
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Ram.accepts_exactly and Proofs.Paging.accepts_exactly
    Then the statement holds for every request
    And prism-code build replays requests answered invalid request
