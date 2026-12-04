function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage an Octave package outside the source tree.
    %   archive = build_pkg(out_dir, mex_file)
    % Inputs: output folder and the compiled ricemath_frame_mex binary.
    % Output: absolute path of ricemath-frame-<version>.tar.gz.
    % Errors: invalid paths, failed enumeration, copies or archive creation.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    % Resolve existing ancestors before creating anything, including symlink parents.
    pending = {};
    ancestor = make_absolute_filename(out_dir);
    while ~exist(ancestor, 'dir')
        [ancestor, leaf, ext] = fileparts(ancestor);
        pending = [{[leaf ext]} pending];
    end
    out_dir = fullfile(canonicalize_file_name(ancestor), pending{:});
    assert(~strcmp(out_dir, root) && ~strncmp(out_dir, [root filesep], length(root) + 1), ...
           'output folder must be outside the source tree');
    if ~exist(out_dir, 'dir')
        [ok, message] = mkdir(out_dir);
        assert(ok, message);
    end
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'MEX file does not exist');
    desc = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(desc, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-frame-' strtrim(version{1})];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_frame_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = ['''' strrep(generator, '''', '''"''"''') ''''];
    [status, listing] = system(['python3 -I ' quoted ' --list']);
    assert(status == 0 && ~isempty(strtrim(listing)), 'cannot enumerate functions');
    index = sprintf('ricemath-frame >> Plane frame and truss mechanics\nMechanics\n');
    for item = strsplit(strtrim(listing), sprintf('\n'))
        index = [index sprintf(' ricemath.frame.%s\n', item{1})];
    end
    index_file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index_file >= 0, 'cannot write package INDEX');
    close_index = onCleanup(@() fclose(index_file));
    fprintf(index_file, '%s', index);
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end
