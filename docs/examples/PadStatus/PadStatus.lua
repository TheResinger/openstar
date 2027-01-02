-- Openstar's own library: the original client does not have it.
local bHasPad, Pad = pcall(require, "OpenstarControllerLib")

local PadStatus = {}

function PadStatus:OnLoad()
    self.xmlDoc = XmlDoc.CreateFromFile("PadStatus.xml")
    self.xmlDoc:RegisterCallback("OnDocLoaded", self)
end

function PadStatus:OnDocLoaded()
    self.wndMain = Apollo.LoadForm(self.xmlDoc, "PadStatusForm", nil, self)
    self.wndMain:Show(false)
    Apollo.RegisterSlashCommand("padstatus", "OnSlashCommand", self)
    Apollo.RegisterEventHandler("OpenstarControllerChanged", "Redraw", self)
    self:Redraw()
end

function PadStatus:OnSlashCommand()
    self.wndMain:Show(not self.wndMain:IsShown())
end

-- The picture of the button bound to an action, or "" if there is none.
local function ButtonSprite(strAction)
    for _, tBinding in ipairs(Pad.GetBindings()) do
        if tBinding.strAction == strAction then
            return tBinding.arSprites[#tBinding.arSprites]
        end
    end
    return ""
end

function PadStatus:Redraw()
    local strStatus = "No controller support"
    if bHasPad then
        if Pad.IsActive() then
            strStatus = "Controller in use"
        elseif Pad.IsConnected() then
            strStatus = "Controller connected"
        else
            strStatus = "No controller"
        end
        self.wndMain:FindChild("JumpButton"):SetSprite(ButtonSprite("Jump"))
    end
    self.wndMain:FindChild("Status"):SetText(strStatus)
end

Apollo.RegisterAddon(PadStatus, false, "", {})
