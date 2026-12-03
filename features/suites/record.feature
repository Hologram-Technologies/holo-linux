Feature: record

  What a machine's record may ask of the page: a display mode the emulator can show, and a terminal size the console can take.

  @KD-01 @build @rejects
  Scenario: A display mode the kernel accepts is 640 to 4095 pixels across and 480 to 4095 down, each a multiple of 8
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Record.display_mode_bounds and Proofs.Record.display_aligned
    Then the statement holds for every display mode
    And prism-code build replays record questions answered record 3145728 and invalid display

  @KD-02 @build @rejects
  Scenario: A display mode the kernel accepts fills at most half the machine's 8 MiB framebuffer, at 4 bytes a pixel
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Record.display_within_half_framebuffer
    Then the statement holds for every display mode
    And prism-code build replays a 1920 by 1080 record question answered invalid display

  @KD-03 @build @rejects
  Scenario: A terminal size the kernel accepts is 1 to 1000 columns and 1 to 1000 rows
    Given the kernel model in app/src
    When prism-code check has the Lean kernel prove Proofs.Record.terminal_bounds
    Then the statement holds for every terminal size
    And prism-code build replays record questions answered invalid terminal
