function test_docs()
    % TEST_DOCS  Keep the published example and function coverage checked.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function check_document(doc, script, output)
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! at = strfind(doc, marker);
%! assert(numel(at), 1);
%! code = regexp(doc(1:at - 1), '```matlab\n([^`]*ricemath.frame[^`]*)```', 'tokens');
%! assert(~isempty(code), 'missing example MATLAB block');
%! assert(code{end}{1}, script);
%! block = regexp(doc(at:end), '```text\n([^`]*)```', 'tokens', 'once');
%! assert(~isempty(block), 'missing example output block');
%! want = strsplit(block{1}, '\n');
%! got = strsplit(output, '\n');
%! assert(numel(got), numel(want), 'example output line count differs');
%! for k = 1:numel(want)
%!   assert(strcmp(got{k}, want{k}), sprintf('example output line %d differs', k));
%! end
%!endfunction

%!test
%! % Given the document, running its example must reproduce its script and output.
%! doc = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! output = evalc(script);
%! check_document(doc, script, output);
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(listing), '\n')
%!   assert(~isempty(strfind(doc, ['ricemath.frame.' name{1} '('])), name{1});
%! end
%! % Given one changed output line, the same check must fail and identify that line.
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! at = strfind(doc, marker);
%! broken = [doc(1:at - 1) strrep(doc(at:end), 'axial stiffness 100', 'axial stiffness 101')];
%! caught = false;
%! try
%!   check_document(broken, script, output);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'output line 1 differs')));
%! end
%! assert(caught);
