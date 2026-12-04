function failures = run_tests()
    % RUN_TESTS  Run the %!test blocks of every test_*.m file in this folder.
    %   failures = run_tests()
    % Output: number of failed or missing tests; the exit code of the gate.
    % Errors: none.
    % Copyright (c) 2026 Kevin J. Rice
    folder = fileparts(mfilename('fullpath'));
    files = dir(fullfile(folder, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        name = files(k).name(1:end - 2);
        [passed, total] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + (total - passed) + (total == 0);
    end
end
