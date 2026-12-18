local wezterm = require 'wezterm'
local M = {}

-- Cache for right status segments
local cache = {
  tunekey = '',
  memory = '',
  last_update_ms = 0,
}

-- Helper to get full path for Homebrew binaries on Apple Silicon Mac
local function get_bin_path(cmd)
  if wezterm.target_triple == "aarch64-apple-darwin" then
    return "/opt/homebrew/bin/" .. cmd
  elseif wezterm.target_triple:find("darwin") then
    return "/usr/local/bin/" .. cmd
  end
  return cmd
end

local function is_process_running(image)
  -- Using 'pgrep -x' can be finicky on BSD (macOS). 
  -- 'pkill -0' is a reliable way to check if a process exists without killing it.
  local success, _, _ = wezterm.run_child_process { "pkill", "-0", "-x", image }
  return success
end

local function get_tunekey_status()
  local success, stdout, _ = wezterm.run_child_process {
    get_bin_path('tunekey'),
    'status'
  }

  if not success or not stdout then
    return ""
  end

  -- Parse cmus output
  local status = stdout:match("status (%w+)")
  local artist = stdout:match("tag artist ([^\n]+)")
  local title = stdout:match("tag title ([^\n]+)")

  if not title then
    title = stdout:match("file ([^\n]+)")
    if title then title = title:match("([^/]+)$") end
  end

  local display_text = ""
  if artist and title then
    display_text = artist .. " - " .. title
  elseif title then
    display_text = title
  else
    display_text = "Unknown Track"
  end

  -- Icons
  if status == "playing" then
    return "󰐊 " .. display_text
  elseif status == "paused" then
    return "󰏤 " .. display_text
  elseif status == "stopped" then
    return "󰓛 Stopped"
  else
    return "󰎊"
  end
end

local function get_memory_usage()
  -- Ensure starship path is correct
  local pcall_ok, success, output, _ = pcall(wezterm.run_child_process, {
    get_bin_path('starship'),
    'module',
    'memory_usage'
  })
  
  if not pcall_ok or not success or not output or output == "" then 
    return "" 
  end

  -- Clean ANSI escape codes and whitespace
  output = output:gsub("\27%[[0-9;]*m", "")
  return output:match("^%s*(.-)%s*$")
end

local function is_stale(window)
  local now_ms = os.time() * 1000
  -- Use a default of 1000ms if not specified in config
  local interval_ms = window:effective_config().status_update_interval or 1000
  return (now_ms - cache.last_update_ms) >= interval_ms
end

local function refresh_cache()
  cache.tunekey = get_tunekey_status() or ''
  cache.memory = get_memory_usage() or ''
  cache.last_update_ms = os.time() * 1000
end

function M.get_right_status_segments(window, pane)
  local domain = pane:get_domain_name()
  local custom_title = pane:get_user_vars().WIN_TITLE
  local items = {}

  -- Only show detailed status for local domains
  if domain == 'local' or domain == 'default' then
    local domain_display = (domain == 'default') and 'MUX' or ''

    if is_stale(window) then
      refresh_cache()
    end

    items = {
      cache.tunekey,
      cache.memory,
      domain_display,
      custom_title
    }
  else
    local m = pane:get_metadata() or {}
    local ms = m.since_last_response_ms or ''
    items = { " " .. ms .. "ms", domain, custom_title }
  end

  local result = {}
  for _, v in ipairs(items) do
    if v and v ~= '' then 
      table.insert(result, v) 
    end
  end
  return result
end

return M
