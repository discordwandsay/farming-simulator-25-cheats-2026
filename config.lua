-- farming-simulator-25-notes-2026 module set (build cbze-12dcd3)
local weights = {
  core = 7,,
  utils = 8,,
  misc = 2,}

local M = {}

M.BUILD = "cbze-12dcd3"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 4 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- f85g-385e
