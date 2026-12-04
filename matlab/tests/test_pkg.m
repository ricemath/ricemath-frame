function test_pkg(folder, root, mex_file)
    % TEST_PKG  Install into a temporary prefix in a separate Octave process.
    % Inputs: temporary folder, checkout root and compiled gateway path.
    % Copyright (c) 2026 Kevin J. Rice
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(folder, mex_file);
    assert(exist(archive, 'file') == 2);
    unpacked = fullfile(folder, 'unpacked');
    mkdir(unpacked);
    untar(archive, unpacked);
    entries = dir(fullfile(unpacked, 'ricemath-frame-*'));
    package = fullfile(unpacked, entries(1).name);
    desc = fileread(fullfile(package, 'DESCRIPTION'));
    copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
                       'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(desc, ['Author: ' copyright])));
    assert(~isempty(strfind(desc, ['Maintainer: ' copyright])));
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(strcmp(fileread(fullfile(package, license{1})), ...
                      fileread(fullfile(root, license{1}))));
    end
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    index = fileread(fullfile(package, 'INDEX'));
    for name = strsplit(strtrim(names), sprintf('\n'))
        assert(~isempty(strfind(index, ['ricemath.frame.' name{1}])));
    end
    forbidden = fullfile(root, 'matlab', 'pkg', 'must-not-be-created');
    caught = false;
    try
        build_pkg(forbidden, mex_file);
    catch err
        caught = ~isempty(strfind(err.message, 'outside the source tree'));
    end
    assert(caught && ~exist(forbidden, 'dir'));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    cleanup = onCleanup(@() uninstall_pkg());
    pkg('load', 'ricemath-frame');
    installed = which('ricemath_frame_mex');
    assert(strncmp(installed, folder, length(folder)));
    version = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                     '^version\s*=\s*"([^"]+)"', 'tokens', 'lineanchors');
    assert(strcmp(ricemath.frame.version(), version{1}{1}));
    assert(~isempty(strfind(desc, ['Version: ' version{1}{1}])));
    assert(~isempty(strfind(desc, 'Depends: octave (>= 8.0.0)')));
    assert(~isempty(strfind(desc, 'License: MIT OR Apache-2.0')));
    assert(isequal(ricemath.frame.fef_uniform(2, 3), [0; -3; -1.5; 0; -3; 1.5]));
end

function uninstall_pkg()
    % Unload before uninstalling so that the MEX binary is no longer in use.
    pkg('unload', 'ricemath-frame');
    clear ricemath_frame_mex ricemath_frame_call;
    pkg('uninstall', '-local', 'ricemath-frame');
end

%!function quoted = quote_shell(value)
%! quoted = ['''' strrep(value, '''', '''"''"''') ''''];
%!endfunction

%!test
%! % Given a MEX binary, temporary install/load must work without checkout binding paths.
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! root = pwd();
%! q = @(s) ['''' strrep(s, '''', '''''') ''''];
%! command = sprintf('addpath(%s); test_pkg(%s, %s, %s);', ...
%!                   q(fullfile(root, 'matlab', 'tests')), q(folder), q(root), ...
%!                   q(which('ricemath_frame_mex')));
%! [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
%!                            quote_shell(command) ' 2>&1']);
%! assert(status == 0, output);
%! assert(isempty(dir(fullfile(folder, 'oct-*'))));
%! clear cleanup;
%! assert(~exist(folder, 'dir'));
