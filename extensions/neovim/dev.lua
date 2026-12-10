local root = assert(vim.env.BEANS_REPO_ROOT, 'Launch with scripts/dev-neovim.sh')
local workspace = vim.fn.getcwd()

vim.cmd('syntax enable')

vim.api.nvim_create_autocmd('FileType', {
  pattern = 'java',
  callback = function(event)
    if vim.bo[event.buf].buftype ~= '' then
      return
    end
    vim.lsp.start({
      name = 'beans',
      cmd = { vim.fs.joinpath(root, 'target/debug/beans-lsp') },
      root_dir = workspace,
      init_options = {
        sidecarJar = vim.fs.joinpath(root, 'sidecar/build/libs/beans-sidecar.jar'),
      },
    }, { bufnr = event.buf })
    vim.keymap.set('n', 'gd', vim.lsp.buf.definition, { buffer = event.buf, desc = 'Go to definition' })
  end,
})

vim.api.nvim_create_autocmd('BufReadCmd', {
  pattern = 'beans:/*',
  callback = function(event)
    -- Neovim jumps to the definition range as soon as the read completes.
    local client = assert(vim.lsp.get_clients({ name = 'beans' })[1], 'No Beans LSP client')
    local response, err = client:request_sync('workspace/textDocumentContent', { uri = event.match }, 3000)
    assert(response, err or 'Beans preview request failed')
    assert(not response.err, response.err and response.err.message)
    local text = response.result.text:gsub('\n$', '')

    vim.bo[event.buf].buftype = 'nofile'
    vim.bo[event.buf].swapfile = false
    vim.api.nvim_buf_set_lines(event.buf, 0, -1, false, vim.split(text, '\n', { plain = true }))
    vim.bo[event.buf].modified = false
    vim.bo[event.buf].readonly = true
    vim.bo[event.buf].modifiable = false
    vim.bo[event.buf].filetype = 'java'
  end,
})
