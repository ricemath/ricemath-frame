function test_pkg()
    % TEST_PKG  Install only into temporary directories and restore package state.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function restore_pkg(folder, old_path, prefix, archprefix, local_list)
%! path(old_path);
%! pkg('prefix', prefix, archprefix);
%! pkg('local_list', local_list);
%! if exist(folder, 'dir'); rmdir(folder, 's'); end
%!endfunction

%!test
%! % Given a MEX binary, building and loading a temporary package uses its installed copy.
%! old_path = path();
%! addpath('matlab/pkg');
%! folder = tempname();
%! mkdir(folder);
%! [prefix, archprefix] = pkg('prefix');
%! local_list = pkg('local_list');
%! cleanup = onCleanup(@() restore_pkg(folder, old_path, prefix, archprefix, local_list));
%! archive = build_pkg(folder, which('ricemath_frame_mex'));
%! assert(exist(archive, 'file'), 2);
%! pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
%! pkg('local_list', fullfile(folder, 'packages'));
%! pkg('install', '-local', archive);
%! rmpath('matlab/src', 'matlab/generated', 'target/matlab');
%! clear ricemath_frame_mex ricemath_frame_call;
%! pkg('load', 'ricemath-frame');
%! installed = which('ricemath_frame_mex');
%! assert(strncmp(installed, folder, length(folder)));
%! assert(ricemath.frame.version(), '0.1.0');
%! assert(ricemath.frame.fef_uniform(2, 3), [0; -3; -1.5; 0; -3; 1.5]);
%! pkg('unload', 'ricemath-frame');
%! clear ricemath_frame_mex ricemath_frame_call;
%! pkg('uninstall', '-local', 'ricemath-frame');
%! clear cleanup;
%! assert(~exist(folder, 'dir'));
