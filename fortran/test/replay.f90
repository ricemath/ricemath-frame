!> Replay the fixtures of the repository, check the model functions and the rejected input.
program test_replay
  use suite, only: replay, models, rejected
  use suite_f32, only: replay_f32 => replay, models_f32 => models, rejected_f32 => rejected
  implicit none
  call replay("../tests/fixtures/values.tsv")
  call replay_f32("../tests/fixtures/values_f32.tsv")
  call models()
  call models_f32()
  call rejected()
  call rejected_f32()
  print "(a)", "replay: ok"
end program test_replay
