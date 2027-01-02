-----------------------------------------------------------------------------------------------
-- ControllerConfig: the controller's buttons and settings, in the style of the Keybind window.
--
-- Copyright (c) 2027 TheResinger. MIT License, see LICENSE.
--
-- Needs Openstar, whose OpenstarControllerLib holds the bindings and settings. Each change is in
-- effect at once, and Undo takes them back one by one.
--
-- The D-pad and the buttons work the window through the library's capture: while it waits for a
-- button the game hears nothing of the controller, so each captured button is a step in the menu
-- and the next capture is begun at once. The sticks are silent meanwhile. View ends that, and
-- the left stick then moves the cursor as in any other window.
--
-- It also has a crosshair, and a main menu: tabs across the top of the screen, each with a list
-- of the game's windows. The game's own Options action opens that, as nothing else uses it.
--
--   /controller               opens or closes the window
--   /controller menu          opens the main menu
-----------------------------------------------------------------------------------------------

require "Apollo"
require "ApolloTimer"
require "GameLib"
require "Window"

local bHasLib, Lib = pcall(require, "OpenstarControllerLib")
if not bHasLib or type(Lib) ~= "table" then
	Lib = nil
end

local ControllerConfig = {}

local kstrTitle = "Controller"
local kstrNeedsOpenstar = "ControllerConfig needs Openstar with controller support. This client has none."
local knPage = 8              -- rows that the layer and up or down go
local knBigStep = 5           -- steps that the layer and left or right go
local knCaptureSeconds = 10   -- how long the library waits for a button
local knCursorCategory = 0    -- the library's category for cursor mode
local knMovementCategory = 3  -- first, as in the Keybind window
local knOtherCategory = -1    -- for actions whose category the game does not name
local kstrHintFont = "CRB_InterfaceSmall"

-- The settings by section. One the client has and this list does not is shown under "Other".
-- nStep is what the D-pad adds; strShow is how a number is written, in hundredths if bPercent.
local ktSections = {
	{ strName = "General", arSettings = { "enabled", "glyphs" } },
	{ strName = "Sticks and triggers", arSettings = { "dead_zone_left", "dead_zone_right", "trigger_point", "walk_below" } },
	{ strName = "Camera and aiming", arSettings = { "turn_speed_x", "turn_speed_y", "turn_curve", "invert_y", "aim_speed" } },
	{ strName = "Targeting", arSettings = { "target_cone", "target_range", "auto_target" } },
	{ strName = "Crosshair", arSettings = { "crosshair_show", "crosshair_target", "crosshair_style", "crosshair_color", "crosshair_size",
		"crosshair_gap", "crosshair_width", "crosshair_opacity", "crosshair_height" } },
	{ strName = "Cursor", arSettings = { "cursor_speed", "cursor_slow", "scroll_speed" } },
}
local ktSettings = {
	enabled         = { strName = "Use the controller", strAbout = "Whether the game listens to controllers at all." },
	glyphs          = { strName = "Button pictures", strAbout = "Whose buttons are shown. Automatic goes by the controller." },
	dead_zone_left  = { strName = "Left stick dead zone", nStep = 0.05, strShow = "%d%%", bPercent = true,
		strAbout = "How far the left stick tilts before it counts. Raise it if you drift." },
	dead_zone_right = { strName = "Right stick dead zone", nStep = 0.05, strShow = "%d%%", bPercent = true,
		strAbout = "How far the right stick tilts before it counts. Raise it if the camera drifts." },
	trigger_point   = { strName = "Trigger point", nStep = 0.05, strShow = "%d%%", bPercent = true,
		strAbout = "How far a trigger is pulled before it counts." },
	walk_below      = { strName = "Walk below", nStep = 0.05, strShow = "%d%%", bPercent = true,
		strAbout = "The left stick walks up to this tilt and runs beyond it." },
	turn_speed_x    = { strName = "Turn speed, sideways", nStep = 10, strShow = "%d\194\176/s",
		strAbout = "How fast the right stick turns at full tilt." },
	turn_speed_y    = { strName = "Turn speed, up and down", nStep = 10, strShow = "%d\194\176/s",
		strAbout = "How fast the right stick looks up and down at full tilt." },
	turn_curve      = { strName = "Turn curve", nStep = 0.1, strShow = "%.1f",
		strAbout = "1 is even. Higher is finer near the middle of the stick." },
	invert_y        = { strName = "Invert up and down", strAbout = "The right stick looks down when you push it up." },
	aim_speed       = { strName = "Ground circle speed", nStep = 1, strShow = "%d m/s",
		strAbout = "How fast the right stick moves the circle of a ground ability." },
	target_cone     = { strName = "Target cone", nStep = 5, strShow = "%d\194\176",
		strAbout = "How wide the cone is that targets are picked in." },
	target_range    = { strName = "Target range", nStep = 2, strShow = "%d m",
		strAbout = "How far the cone that targets are picked in reaches." },
	auto_target     = { strName = "Target when attacking", strAbout = "An attack with no target takes the enemy in the cone." },
	cursor_speed    = { strName = "Cursor speed", nStep = 0.1, strShow = "%.1f",
		strAbout = "How many heights of the screen the left stick moves the cursor in a second." },
	cursor_slow     = { strName = "Cursor speed over buttons", nStep = 0.05, strShow = "%d%%", bPercent = true,
		strAbout = "How much of the cursor's speed is left over a button. 100% does not slow it." },
	scroll_speed    = { strName = "Scroll speed", nStep = 1, strShow = "%d",
		strAbout = "How many notches of the mouse wheel the right stick scrolls in a second." },
	crosshair_show    = { strName = "Show crosshair", strAbout = "When a crosshair is in the middle of the screen." },
	crosshair_target  = { strName = "Target with crosshair",
		strAbout = "On a button: Target Nearest Enemy and attacks take who is under it. Automatic needs no button." },
	crosshair_style   = { strName = "Style", strAbout = "What the crosshair is made of." },
	crosshair_color   = { strName = "Color", strAbout = "It has a dark edge, so it shows on any ground." },
	crosshair_size    = { strName = "Length", nStep = 1, strShow = "%d", strAbout = "How long the four lines are." },
	crosshair_gap     = { strName = "Gap", nStep = 1, strShow = "%d", strAbout = "How far the lines stay from the middle." },
	crosshair_width   = { strName = "Thickness", nStep = 1, strShow = "%d", strAbout = "How thick the lines and the dot are." },
	crosshair_opacity = { strName = "Opacity", nStep = 0.05, strShow = "%d%%", bPercent = true,
		strAbout = "How solid the crosshair is." },
	crosshair_height  = { strName = "Height", nStep = 0.01, strShow = "%d%%", bPercent = true,
		strAbout = "How far above the middle of the screen it is. Below 0 it is under the middle." },
}

-- The settings that are this addon's own, as Lib.GetSettingInfo describes the client's.
local ktOwnSettings = {
	{ strName = "crosshair_show", strType = "choice", default = "controller", arChoices = { "off", "controller", "combat", "always" } },
	{ strName = "crosshair_style", strType = "choice", default = "crossdot", arChoices = { "cross", "crossdot", "dot" } },
	{ strName = "crosshair_color", strType = "choice", default = "white",
		arChoices = { "white", "green", "cyan", "yellow", "red", "magenta" } },
	{ strName = "crosshair_size", strType = "number", default = 8, nMin = 2, nMax = 24 },
	{ strName = "crosshair_gap", strType = "number", default = 5, nMin = 0, nMax = 16 },
	{ strName = "crosshair_width", strType = "number", default = 2, nMin = 1, nMax = 6 },
	{ strName = "crosshair_opacity", strType = "number", default = 0.8, nMin = 0.1, nMax = 1 },
	{ strName = "crosshair_height", strType = "number", default = 0, nMin = -0.3, nMax = 0.3 },
}
local ktColors = { white = "ffffffff", green = "ff40ff40", cyan = "ff31fcf6", yellow = "ffffe030", red = "ffff3030",
	magenta = "ffff40ff" }

-- The main menu. Its entries are those of the game's interface menu, known by the event that opens
-- each, or by the action where there is no event. What is not here, as other addons' windows, goes
-- to the last tab.
local kstrMenuAction = "Options"
local kstrOtherTab = "Addons"
local knMenuRows = 15
local knMenuRowHeight, knMenuTabWidth = 30, 140
local ktMenuTabs = {
	{ strName = "Character", arEntries = { "ToggleCharacterWindow", "InterfaceMenu_ToggleInventory", "ToggleAbilitiesWindow",
		"TogglePrimalMatrix", "ToggleNonCombatSpellbook", "GenericEvent_ToggleCostumes", "GenericEvent_ToggleCollectiblesWindow",
		"GenericEvent_InterfaceMenu_ToggleEngraving", "ToggleTradeskills", "ToggleLevelUpUnlockWindow" } },
	{ strName = "Duty", arEntries = { "ToggleQuestLog", "ToggleGroupFinder", "ToggleChallengesWindow",
		"GenericEvent_InterfaceMenu_OpenContracts", "PlayerPathShow" } },
	{ strName = "Logs", arEntries = { "ToggleAchievementWindow", "InterfaceMenu_ToggleLoreWindow", "GenericEvent_ToggleReputation",
		"ToggleLeaderboardsWindow" } },
	{ strName = "Travel", arEntries = { "ToggleZoneMap", "InterfaceMenu_InvokeTaxiWindow" } },
	{ strName = "Social", arEntries = { "ToggleSocialWindow", "ToggleMailWindow", "ToggleWhoWindow",
		"InterfaceMenu_ToggleMarketplaceListings" } },
	{ strName = "System", arEntries = { "ControllerConfig_Toggle", "InterfaceMenu_Keybindings", "InterfaceMenu_ToggleMacro",
		"Escape", "Store", "GenericEvent_ToggleAccountInventory", "WelcomeWindow_Toggle", "TogglePlayerTicketWindow" } },
}
local ktMenuAbout = {
	ToggleCharacterWindow = "Your stats, your gear and your titles.",
	InterfaceMenu_ToggleInventory = "Your bags and your money.",
	ToggleAbilitiesWindow = "Pick the abilities on your action bar, their tiers and your AMPs.",
	TogglePrimalMatrix = "Spend primal essence on lasting upgrades.",
	ToggleNonCombatSpellbook = "Mounts, recalls and other abilities outside combat.",
	GenericEvent_ToggleCostumes = "Change how your gear looks.",
	GenericEvent_ToggleCollectiblesWindow = "Your mounts and pets, and how your mounts look.",
	GenericEvent_InterfaceMenu_ToggleEngraving = "Put runes into your gear.",
	ToggleTradeskills = "Your tradeskills, their schematics and talents.",
	ToggleLevelUpUnlockWindow = "What each level unlocks.",
	ToggleQuestLog = "All your current and finished quests, with their objectives.",
	ToggleGroupFinder = "Queue for dungeons, adventures, raids and PvP, or find a group.",
	ToggleChallengesWindow = "The challenges you have found, and their rewards.",
	GenericEvent_InterfaceMenu_OpenContracts = "Your contracts and the rewards for them.",
	PlayerPathShow = "Your path's missions and rewards.",
	ToggleAchievementWindow = "The achievements you have and those still to get.",
	InterfaceMenu_ToggleLoreWindow = "The journals, data cubes and articles you have found.",
	GenericEvent_ToggleReputation = "How the factions think of you.",
	ToggleLeaderboardsWindow = "The best times and ratings.",
	ToggleZoneMap = "The map of the zone and of the world.",
	InterfaceMenu_InvokeTaxiWindow = "Travel at once to a place you can reach by rapid transport.",
	ToggleSocialWindow = "Friends, guild, circles and neighbors.",
	ToggleMailWindow = "Read and send mail.",
	ToggleWhoWindow = "Who is near you or in your zone.",
	InterfaceMenu_ToggleMarketplaceListings = "What you are selling and bidding on.",
	ControllerConfig_Toggle = "The controller's buttons and settings, and the crosshair.",
	InterfaceMenu_Keybindings = "The keyboard's and the mouse's bindings.",
	InterfaceMenu_ToggleMacro = "Make and edit macros.",
	Escape = "The game's options, logging out and leaving the game.",
	Store = "The in-game store.",
	GenericEvent_ToggleAccountInventory = "Items and currency that belong to your whole account.",
	WelcomeWindow_Toggle = "News and daily rewards.",
	TogglePlayerTicketWindow = "Ask the game's support for help.",
}
local ktChoiceNames = { auto = "Automatic", xbox = "Xbox", playstation = "PlayStation", steamdeck = "Steam Deck",
	off = "Off", button = "On a button", controller = "With the controller", combat = "In combat", always = "Always",
	cross = "Cross", crossdot = "Cross and dot", dot = "Dot",
	white = "White", green = "Green", cyan = "Cyan", yellow = "Yellow", red = "Red", magenta = "Magenta" }

-- The button that is held for the second action of the others: LB, or LT in the first clients with
-- the library. It cannot be captured alone, so the tabs are on the other pair.
local kstrLayer = Lib and not Lib.GetSprites("LB+A") and "LT" or "LB"
local kstrTabPrev, kstrTabNext, kstrCollapse = "LT", "RT", "RB"
if kstrLayer == "LT" then
	kstrTabPrev, kstrTabNext, kstrCollapse = "LB", "RB", "RT"
end
local ktLayerNames = { LB = { xbox = "LB" }, LT = { xbox = "LT" } } -- L1 and L2 elsewhere

-- The client keeps the stun breakout on the D-pad, along with whatever else is there. These rows
-- show that and cannot be changed.
local ktBreakout = { StunBreakoutUp = "Up", StunBreakoutDown = "Down", StunBreakoutLeft = "Left", StunBreakoutRight = "Right" }
local kstrBreakout = "Tapped to break out of a stun, as the left stick is. Always on the D-pad, along with what else is there."

local function Same(strA, strB)
	return string.lower(strA) == string.lower(strB)
end

local function SameValue(a, b)
	if type(a) == "number" and type(b) == "number" then
		return math.abs(a - b) < 0.005
	end
	return a == b
end

local function IsWindow(wnd)
	return wnd ~= nil and wnd:IsValid()
end

local function SetPicture(wnd, strSprite)
	wnd:SetSprite(strSprite or "")
	wnd:Show(strSprite ~= nil, true)
end

-----------------------------------------------------------------------------------------------
-- Life of the addon
-----------------------------------------------------------------------------------------------

function ControllerConfig:new(o)
	o = o or {}
	setmetatable(o, self)
	self.__index = self
	o.tCollapsed = {}    -- by section key
	o.tHidden = {}       -- see RememberHidden
	o.tOwn = {}          -- the addon's own settings
	for _, tInfo in ipairs(ktOwnSettings) do
		o.tOwn[tInfo.strName] = tInfo.default
	end
	o.tMenuData = {}     -- what other addons put in the interface menu
	o.tMenuRow = {}      -- by tab, the row last chosen
	return o
end

function ControllerConfig:Init()
	Apollo.RegisterAddon(self, Lib ~= nil, kstrTitle, {})
end

function ControllerConfig:OnLoad()
	Apollo.RegisterSlashCommand("controller", "OnSlashCommand", self)
	if not Lib then
		return
	end
	self.xmlDoc = XmlDoc.CreateFromFile("ControllerConfig.xml")

	Apollo.RegisterEventHandler("OpenstarControllerChanged", "OnControllerChanged", self)
	Apollo.RegisterEventHandler("OpenstarControllerCaptured", "OnControllerCaptured", self)
	Apollo.RegisterEventHandler("InterfaceMenuListHasLoaded", "OnInterfaceMenuListHasLoaded", self)
	Apollo.RegisterEventHandler("ControllerConfig_Toggle", "Toggle", self)
	Apollo.RegisterEventHandler("WindowManagementReady", "OnWindowManagementReady", self)
	Apollo.RegisterEventHandler("InterfaceMenuList_NewAddOn", "OnNewMenuEntry", self)
	Apollo.RegisterEventHandler("InvokeOptionsDialog", "OpenMenu", self)
	Apollo.RegisterEventHandler("UnitEnteredCombat", "OnUnitEnteredCombat", self)

	self.timerCountdown = ApolloTimer.Create(1, true, "OnCountdown", self)
	self.timerCountdown:Stop()
	self.timerSlider = ApolloTimer.Create(0.2, false, "OnSliderRest", self)
	self.timerSlider:Stop()
	self.timerCheck = ApolloTimer.Create(0.5, false, "OnCheckChange", self)
	self.timerCheck:Stop()
	self.xmlDoc:RegisterCallback("OnDocumentReady", self)
end

function ControllerConfig:OnDocumentReady()
	self.wndCrosshair = Apollo.LoadForm(self.xmlDoc, "Crosshair", "InWorldHudStratum", self)
	self:UpdateCrosshair()
end

function ControllerConfig:OnInterfaceMenuListHasLoaded()
	Event_FireGenericEvent("InterfaceMenuList_NewAddOn", kstrTitle,
		{ "ControllerConfig_Toggle", "", "Icon_Windows32_UI_CRB_InterfaceMenu_Keybindings" })
end

function ControllerConfig:OnWindowManagementReady()
	Event_FireGenericEvent("WindowManagementRegister", { strName = kstrTitle })
end

-- From the game's options.
function ControllerConfig:OnConfigure()
	self:Open()
end

function ControllerConfig:OnSlashCommand(strCommand, strArgs)
	if Lib and string.lower(strArgs or "") == "menu" then
		self:OpenMenu()
	else
		self:Toggle()
	end
end

function ControllerConfig:OnSave(eLevel)
	if eLevel ~= GameLib.CodeEnumAddonSaveLevel.General or not Lib then
		return nil
	end
	-- The UI is closing: hand the controller back to the game.
	if self.bWaiting then
		Lib.StopCapture()
		self.bWaiting = false
	end
	return { tHidden = self.tHidden, tOwn = self.tOwn }
end

function ControllerConfig:OnRestore(eLevel, tData)
	if eLevel ~= GameLib.CodeEnumAddonSaveLevel.General or type(tData) ~= "table" then
		return
	end
	if type(tData.tOwn) == "table" then
		for strSetting, value in pairs(tData.tOwn) do
			self:SetOwnSetting(strSetting, value)
		end
		self:UpdateCrosshair()
	end
	if type(tData.tHidden) ~= "table" then
		return
	end
	for strAction, tSaved in pairs(tData.tHidden) do
		if type(strAction) == "string" and type(tSaved) == "table" and type(tSaved.strName) == "string"
			and type(tSaved.idCategory) == "number" and type(tSaved.nIndex) == "number" then
			self.tHidden[strAction] = { strName = tSaved.strName, idCategory = tSaved.idCategory, nIndex = tSaved.nIndex }
		end
	end
end

-----------------------------------------------------------------------------------------------
-- The window
-----------------------------------------------------------------------------------------------

function ControllerConfig:IsOpen()
	return IsWindow(self.wndMain) and self.wndMain:IsShown()
end

function ControllerConfig:Toggle()
	if self:IsOpen() then
		self.wndMain:Close()
	else
		self:Open()
	end
end

function ControllerConfig:Open()
	if not Lib then
		Print(kstrNeedsOpenstar)
		return
	end
	if self:IsOpen() then
		self.wndMain:ToFront()
		return
	end
	self:CloseMenu()
	self.wndMain = Apollo.LoadForm(self.xmlDoc, "ControllerForm", nil, self)
	if not self.wndMain then
		return
	end
	Event_FireGenericEvent("WindowManagementAdd", { wnd = self.wndMain, strName = kstrTitle })

	self.bDpad = true            -- the D-pad works the window, not the stick's cursor
	self.strBinding = nil        -- the action that waits for a button
	self.fnConfirmed = nil       -- what Yes does, while the question is up
	self.tUndo = {}              -- what takes each change back, the last one at the end
	self.tSliding = nil          -- the slider the mouse moves, not yet told to the client
	self.tCheck = nil
	self.tFocus = {}             -- by tab, the entry the D-pad is on

	self.tLists = { Bindings = self.wndMain:FindChild("BindingsList"), Settings = self.wndMain:FindChild("SettingsList") }
	self.tFooter = {
		{ strKind = "button", wnd = self.wndMain:FindChild("RestoreBtn"), strHandler = "OnRestoreDefaults",
			strAbout = "Put every button and setting back as it was at first." },
		{ strKind = "button", wnd = self.wndMain:FindChild("CloseBtn"), strHandler = "OnCloseBtn",
			strAbout = "Changes are saved as you make them." },
	}
	self.tEntries = { Bindings = self:BuildBindings(), Settings = self:BuildSettings() }

	self.strTab = "Bindings"
	self.wndMain:FindChild("BindingsTab"):SetData("Bindings")
	self.wndMain:FindChild("SettingsTab"):SetData("Settings")
	self.wndMain:FindChild("BindingsTab"):SetCheck(true)

	self:Refresh()
	self:ArrangeList("Bindings")
	self:ArrangeList("Settings")
	self.wndMain:Invoke()
	self:ShowTab("Bindings")
	self:WaitForButton()
end

function ControllerConfig:OnCloseBtn()
	if self:IsOpen() then
		self.wndMain:Close()
	end
end

-- However it was closed: by a button, by Escape or by the game.
function ControllerConfig:OnWindowClosed(wndHandler, wndControl)
	if wndHandler ~= wndControl or not IsWindow(self.wndMain) then
		return
	end
	self:CommitSlider()
	self.timerCountdown:Stop()
	self.strBinding = nil
	if self.bWaiting then
		Lib.StopCapture()
		self.bWaiting = false
	end
	local wndMain = self.wndMain
	self.wndMain, self.tLists, self.tEntries, self.tFooter, self.tFocus = nil, nil, nil, nil, nil
	wndMain:Destroy()
	self:WaitForButton() -- the menu may have opened meanwhile, as this comes late
end

function ControllerConfig:AddSection(tEntries, strTab, strKey, strName)
	local wnd = Apollo.LoadForm(self.xmlDoc, "SectionRow", self.tLists[strTab], self)
	local tSection = { strKind = "section", wnd = wnd, strKey = strKey, strTab = strTab, strAbout = strName }
	wnd:SetText(strName)
	wnd:SetData(tSection)
	wnd:SetCheck(self.tCollapsed[strKey] == true)
	table.insert(tEntries, tSection)
	return tSection
end

function ControllerConfig:AddRow(tEntries, tSection, strForm, tEntry)
	local wnd = Apollo.LoadForm(self.xmlDoc, strForm, self.tLists[tSection.strTab], self)
	tEntry.wnd, tEntry.tSection = wnd, tSection
	wnd:SetData(tEntry)
	wnd:FindChild("Name"):SetText(tEntry.strName)
	wnd:Show(not self.tCollapsed[tSection.strKey], true)
	table.insert(tEntries, tEntry)
	return tEntry
end

-- The client lists some actions, Escape among them, only while they have a button. One that
-- lost it is kept here, so that it can get another.
function ControllerConfig:RememberHidden(arActions)
	local tShown = {}
	for _, tAction in ipairs(arActions) do
		tShown[tAction.strAction] = true
	end
	for strAction, tKept in pairs(self.tHidden) do
		if not tShown[strAction] then
			table.insert(arActions, { strAction = strAction, strActionLocalized = tKept.strName,
				idCategory = tKept.idCategory, nDisplayIndex = tKept.nIndex })
		end
	end
	for _, tAction in ipairs(arActions) do
		if tAction.idCategory == 1 or tAction.idCategory == 9 then
			self.tHidden[tAction.strAction] = { strName = tAction.strActionLocalized, idCategory = tAction.idCategory,
				nIndex = tAction.nDisplayIndex }
		end
	end
end

function ControllerConfig:BuildBindings()
	local arActions = Lib.GetActions()
	self:RememberHidden(arActions)

	-- The game does not list this one, and has no use for it.
	local tMenuAction
	for _, tAction in ipairs(arActions) do
		if tAction.strAction == kstrMenuAction then
			tMenuAction = tAction
		end
	end
	if not tMenuAction then
		tMenuAction = { strAction = kstrMenuAction }
		table.insert(arActions, tMenuAction)
	end
	tMenuAction.strActionLocalized, tMenuAction.idCategory, tMenuAction.nDisplayIndex = "Main Menu", knCursorCategory, -1

	local tCategories = { [knCursorCategory] = { strName = "Windows", nOrder = 1, arActions = {} } }
	for _, tCategory in ipairs(GameLib.GetInputActionCategories()) do
		tCategories[tCategory.nCategoryId] = { strName = tCategory.strName, arActions = {},
			nOrder = tCategory.nCategoryId == knMovementCategory and 0 or 2 }
	end
	for _, tAction in ipairs(arActions) do
		local tCategory = tCategories[tAction.idCategory]
		if not tCategory or not tCategory.strName or tCategory.strName == "" then
			tCategories[knOtherCategory] = tCategories[knOtherCategory] or { strName = "Other", nOrder = 3, arActions = {} }
			tCategory = tCategories[knOtherCategory]
		end
		table.insert(tCategory.arActions, tAction)
	end

	local arCategories = {}
	for idCategory, tCategory in pairs(tCategories) do
		if #tCategory.arActions > 0 then
			tCategory.strKey = "Bindings" .. idCategory
			table.insert(arCategories, tCategory)
		end
	end
	table.sort(arCategories, function(a, b)
		if a.nOrder ~= b.nOrder then
			return a.nOrder < b.nOrder
		end
		return a.strName < b.strName
	end)

	local tEntries = {}
	for _, tCategory in ipairs(arCategories) do
		table.sort(tCategory.arActions, function(a, b)
			if a.nDisplayIndex ~= b.nDisplayIndex then
				return a.nDisplayIndex < b.nDisplayIndex
			end
			return a.strAction < b.strAction
		end)
		local tSection = self:AddSection(tEntries, "Bindings", tCategory.strKey, tCategory.strName)
		for _, tAction in ipairs(tCategory.arActions) do
			local tEntry = self:AddRow(tEntries, tSection, "BindingRow", { strKind = "binding",
				strAction = tAction.strAction, strName = tAction.strActionLocalized, strButtons = "" })
			if tAction == tMenuAction then
				tEntry.strAbout = "Opens the main menu, from which you get to every window of the game."
			elseif tAction.idCategory == knCursorCategory then
				tEntry.strAbout = "Turns the cursor for windows on and off. The left stick moves it, and A clicks."
			end
			tEntry.strFixed = ktBreakout[tAction.strAction]
			if tEntry.strFixed then
				tEntry.strAbout = kstrBreakout
				tEntry.wnd:FindChild("BindBtn"):Enable(false)
				Apollo.LoadForm(self.xmlDoc, "SharedIcon", tEntry.wnd, self)
			end
			tEntry.wnd:FindChild("BindBtn"):SetData(tEntry)
		end
	end
	return tEntries
end

function ControllerConfig:BuildSettings()
	local tInfos, tPlaced = {}, {}
	local arInfos = Lib.GetSettingInfo()
	for _, tInfo in ipairs(ktOwnSettings) do
		table.insert(arInfos, tInfo)
	end
	for _, tInfo in ipairs(arInfos) do
		tInfos[tInfo.strName] = tInfo
	end

	local arSections = {}
	for _, tSection in ipairs(ktSections) do
		table.insert(arSections, tSection)
		for _, strSetting in ipairs(tSection.arSettings) do
			tPlaced[strSetting] = true
		end
	end
	local tOther = { strName = "Other", arSettings = {} }
	for _, tInfo in ipairs(arInfos) do
		if not tPlaced[tInfo.strName] then
			table.insert(tOther.arSettings, tInfo.strName)
		end
	end
	table.insert(arSections, tOther)

	local tEntries = {}
	for _, tPlan in ipairs(arSections) do
		local tSection
		for _, strSetting in ipairs(tPlan.arSettings) do
			local tInfo = tInfos[strSetting]
			if tInfo then
				tSection = tSection or self:AddSection(tEntries, "Settings", "Settings" .. tPlan.strName, tPlan.strName)
				self:AddSetting(tEntries, tSection, tInfo)
			end
		end
	end
	return tEntries
end

function ControllerConfig:AddSetting(tEntries, tSection, tInfo)
	local tKnown = ktSettings[tInfo.strName] or { strName = string.gsub(tInfo.strName, "_", " ") }
	local tEntry = { strKind = "setting", strSetting = tInfo.strName, tInfo = tInfo, strName = tKnown.strName,
		strAbout = tKnown.strAbout, strShow = tKnown.strShow or "%.2f", bPercent = tKnown.bPercent }
	if tInfo.strType == "number" then
		tEntry.nStep = tKnown.nStep or (tInfo.nMax - tInfo.nMin) / 20
		self:AddRow(tEntries, tSection, "NumberRow", tEntry)
		tEntry.wndSlider = tEntry.wnd:FindChild("Slider")
		tEntry.wndSlider:SetMinMax(tInfo.nMin, tInfo.nMax, tEntry.nStep)
		tEntry.wndSlider:SetData(tEntry)
	else
		self:AddRow(tEntries, tSection, "ChoiceRow", tEntry)
		tEntry.wnd:FindChild("ChoiceBtn"):SetData(tEntry)
	end
end

-----------------------------------------------------------------------------------------------
-- What is shown
-----------------------------------------------------------------------------------------------

-- Everything that depends on the client's state. The rows stay as they are.
function ControllerConfig:Refresh()
	local tBound = {}
	for _, tBinding in ipairs(Lib.GetBindings()) do
		tBound[string.lower(tBinding.strAction)] = tBinding
	end
	for _, tEntry in ipairs(self.tEntries.Bindings) do
		if tEntry.strKind == "binding" then
			local tBinding = tBound[string.lower(tEntry.strAction)]
			tEntry.strButtons = tBinding and tBinding.strButtons or ""
			tEntry.arSprites = tBinding and tBinding.arSprites or {}
			if tEntry.strFixed then
				tEntry.strButtons = tEntry.strFixed
				tEntry.arSprites = Lib.GetSprites(tEntry.strFixed) or {}
			end
			self:DrawBinding(tEntry)
		end
	end

	local tValues = self:SettingValues()
	for _, tEntry in ipairs(self.tEntries.Settings) do
		if tEntry.strKind == "setting" and tEntry ~= self.tSliding then
			tEntry.value = tValues[tEntry.strSetting]
			self:DrawSetting(tEntry)
		end
	end

	SetPicture(self.wndMain:FindChild("TabPrevIcon"), self:ButtonSprite(kstrTabPrev))
	SetPicture(self.wndMain:FindChild("TabNextIcon"), self:ButtonSprite(kstrTabNext))
	SetPicture(self.wndMain:FindChild("CollapseIcon"), self:ButtonSprite(kstrCollapse))
	SetPicture(self.wndMain:FindChild("UndoIcon"), self:ButtonSprite("Y"))
	SetPicture(self.wndMain:FindChild("YesIcon"), self:ButtonSprite("A"))
	SetPicture(self.wndMain:FindChild("NoIcon"), self:ButtonSprite("B"))
	self:DrawFocus()
end

-- The picture of a button that works the window; none while the D-pad does not.
function ControllerConfig:ButtonSprite(strButton)
	local arSprites = self:DpadWorks() and Lib.GetSprites(strButton)
	return arSprites and arSprites[1] or nil
end

function ControllerConfig:DpadWorks()
	return self.bDpad and Lib.IsConnected()
end

function ControllerConfig:DrawBinding(tEntry)
	local wndBtn = tEntry.wnd:FindChild("BindBtn")
	local arSprites = tEntry.arSprites
	local bWaits = self.strBinding == tEntry.strAction
	if bWaits then
		arSprites = {}
		wndBtn:SetText(string.format("Press a button (%d)", self.nSecondsLeft))
	else
		wndBtn:SetText("")
	end
	SetPicture(wndBtn:FindChild("Icon"), #arSprites == 1 and arSprites[1] or nil)
	SetPicture(wndBtn:FindChild("IconLayer"), #arSprites == 2 and arSprites[1] or nil)
	SetPicture(wndBtn:FindChild("IconButton"), #arSprites == 2 and arSprites[2] or nil)
end

function ControllerConfig:ValueText(tEntry, value)
	if type(value) == "boolean" then
		return value and "On" or "Off"
	elseif type(value) == "number" then
		local nShown = tEntry.bPercent and value * 100 or value
		-- %d cuts off, and 0.35 * 100 is a little less than 35.
		return string.format(tEntry.strShow, string.find(tEntry.strShow, "%%d") and math.floor(nShown + 0.5) or nShown)
	end
	return ktChoiceNames[value] or tostring(value)
end

function ControllerConfig:DrawSetting(tEntry)
	if tEntry.wndSlider then
		tEntry.wnd:FindChild("Value"):SetText(self:ValueText(tEntry, tEntry.value))
		if tEntry ~= self.tSliding then
			tEntry.wndSlider:SetValue(tEntry.value)
		end
	else
		tEntry.wnd:FindChild("ChoiceBtn"):SetText(self:ValueText(tEntry, tEntry.value))
	end
end

function ControllerConfig:ArrangeList(strTab)
	local bAllCollapsed = true
	for _, tEntry in ipairs(self.tEntries[strTab]) do
		if tEntry.strKind == "section" then
			tEntry.wnd:SetCheck(self.tCollapsed[tEntry.strKey] == true)
			bAllCollapsed = bAllCollapsed and self.tCollapsed[tEntry.strKey] == true
		else
			tEntry.wnd:Show(not self.tCollapsed[tEntry.tSection.strKey], true)
		end
	end
	self.tLists[strTab]:ArrangeChildrenVert()
	if strTab == self.strTab then
		self.bAllCollapsed = bAllCollapsed
		self.wndMain:FindChild("CollapseBtn"):SetText(bAllCollapsed and "Expand All Sections" or "Collapse All Sections")
	end
end

function ControllerConfig:ShowTab(strTab)
	self:CommitSlider()
	self.strTab = strTab
	for strEach, wndList in pairs(self.tLists) do
		wndList:Show(strEach == strTab, true)
	end
	self.wndMain:FindChild("BindingsTab"):SetCheck(strTab == "Bindings")
	self.wndMain:FindChild("SettingsTab"):SetCheck(strTab == "Settings")
	self.wndMain:FindChild("HeadName"):SetText(strTab == "Bindings" and "Action" or "Setting")
	self.wndMain:FindChild("HeadValue"):SetText(strTab == "Bindings" and "Button" or "Value")
	self:ArrangeList(strTab)
	local tFocus = self.tFocus[strTab]
	if not tFocus then
		local tVisible = self:VisibleEntries()
		tFocus = tVisible[1].strKind == "section" and tVisible[2] or tVisible[1]
	end
	self:SetFocus(tFocus, true)
end

-- Text that stays until the focus moves. Without one, what the focused entry is for.
function ControllerConfig:SetMessage(strMessage)
	self.strMessage = strMessage
	local tFocus = self:Focus()
	self.wndMain:FindChild("Message"):SetText(strMessage or tFocus and (tFocus.strAbout or tFocus.strName) or "")
end

function ControllerConfig:AddHint(strButton, strText, strButton2)
	local strSprite = self:ButtonSprite(strButton)
	if not strSprite then
		return
	end
	local wndHints = self.wndMain:FindChild("Hints")
	local wndHint = Apollo.LoadForm(self.xmlDoc, "Hint", wndHints, self)
	local wndText = wndHint:FindChild("Text")
	local nLeft = strButton2 and 50 or 28
	SetPicture(wndHint:FindChild("Icon"), strSprite)
	SetPicture(wndHint:FindChild("Icon2"), strButton2 and self:ButtonSprite(strButton2) or nil)
	wndText:SetAnchorOffsets(nLeft, 0, 0, 0)
	wndText:SetText(strText)
	wndHint:SetAnchorOffsets(0, 0, nLeft + Apollo.GetTextWidth(kstrHintFont, strText) + 16, 0)
end

-- What the buttons do to the entry the D-pad is on.
function ControllerConfig:DrawHints()
	local wndHints = self.wndMain:FindChild("Hints")
	wndHints:DestroyChildren()
	local tFocus = self:Focus()
	local bOffer = Lib.IsConnected() and not self.bDpad
	self.wndMain:FindChild("UseDpadBtn"):Show(bOffer, true)
	if self.strBinding or self.fnConfirmed or not tFocus then
		return
	end
	if tFocus.strKind == "section" then
		self:AddHint("A", self.tCollapsed[tFocus.strKey] and "Expand" or "Collapse")
	elseif tFocus.strKind == "binding" and not tFocus.strFixed then
		self:AddHint("A", "Change")
		if tFocus.strButtons ~= "" then
			self:AddHint("X", "Clear")
		end
	elseif tFocus.strKind == "setting" then
		if tFocus.tInfo.strType ~= "number" then
			self:AddHint("A", "Change")
		end
		if not SameValue(tFocus.value, tFocus.tInfo.default) then
			self:AddHint("X", "Default")
		end
	elseif tFocus.strKind == "button" then
		self:AddHint("A", "Select")
	end
	if tFocus.strKind == "setting" then
		self:AddHint("Left", "Adjust", "Right")
	elseif tFocus.strKind ~= "button" then
		self:AddHint("Left", "Section", "Right")
	end
	self:AddHint("View", "Cursor")
	self:AddHint("B", "Close")
	wndHints:ArrangeChildrenHorz()
end

-----------------------------------------------------------------------------------------------
-- The focus
-----------------------------------------------------------------------------------------------

function ControllerConfig:Focus()
	return self.tFocus and self.tFocus[self.strTab]
end

function ControllerConfig:VisibleEntries()
	local tVisible = {}
	for _, tEntry in ipairs(self.tEntries[self.strTab]) do
		if tEntry.strKind == "section" or not self.tCollapsed[tEntry.tSection.strKey] then
			table.insert(tVisible, tEntry)
		end
	end
	for _, tEntry in ipairs(self.tFooter) do
		table.insert(tVisible, tEntry)
	end
	return tVisible
end

function ControllerConfig:SetFocus(tEntry, bScroll)
	local tWas = self:Focus()
	if tWas then
		tWas.wnd:FindChild("Focus"):Show(false, true)
	end
	-- The footer is shared by the tabs, so the other one may have left its mark there.
	for _, tButton in ipairs(self.tFooter) do
		tButton.wnd:FindChild("Focus"):Show(false, true)
	end
	self.tFocus[self.strTab] = tEntry
	if bScroll and tEntry.strKind ~= "button" then
		self:ScrollTo(tEntry)
	end
	self:SetMessage(nil)
	self:DrawFocus()
end

-- Scrolls as little as shows the entry and the one on each side of it, so that the first row of
-- a section brings the section's name along.
function ControllerConfig:ScrollTo(tEntry)
	local wndList = self.tLists[self.strTab]
	local nTop, nFrom, nTo = 0, 0, 0
	local nBefore, bPassed = 0, false
	for _, tEach in ipairs(self:VisibleEntries()) do
		if tEach.strKind == "button" then
			break
		end
		local nHeight = tEach.wnd:GetHeight()
		if bPassed then
			nTo = nTop + nHeight
			break
		elseif tEach == tEntry then
			nFrom, nTo, bPassed = nTop - nBefore, nTop + nHeight, true
		end
		nTop, nBefore = nTop + nHeight, nHeight
	end
	local nAt, nPage = wndList:GetVScrollPos(), wndList:GetHeight()
	if nFrom < nAt then
		wndList:SetVScrollPos(nFrom)
	elseif nTo > nAt + nPage then
		wndList:SetVScrollPos(nTo - nPage)
	end
end

function ControllerConfig:DrawFocus()
	local tFocus = self:Focus()
	if tFocus then
		tFocus.wnd:FindChild("Focus"):Show(self:DpadWorks(), true)
	end
	local bCrosshair = tFocus ~= nil and tFocus.strSetting ~= nil and string.find(tFocus.strSetting, "^crosshair_") ~= nil
	self.wndMain:FindChild("Preview"):Show(bCrosshair, true)
	self.wndMain:FindChild("Message"):SetAnchorOffsets(55, -202, bCrosshair and -266 or -180, -140)
	if bCrosshair then
		self:DrawCrosshair(self.wndMain:FindChild("Preview"))
	end
	self.wndMain:FindChild("UndoBtn"):Show(#self.tUndo > 0 and not self.strBinding, true)
	self:DrawHints()
end

function ControllerConfig:MoveFocus(nBy, bWrap)
	local tVisible, nAt = self:VisibleEntries(), 1
	for i, tEntry in ipairs(tVisible) do
		if tEntry == self:Focus() then
			nAt = i
		end
	end
	local nTo = nAt + nBy
	if bWrap then
		nTo = (nTo - 1) % #tVisible + 1
	else
		nTo = math.max(1, math.min(#tVisible, nTo))
	end
	self:SetFocus(tVisible[nTo], true)
end

-- To the section before or after, and its first row if it is open.
function ControllerConfig:MoveSection(nBy)
	local tVisible, tStarts, nAt = self:VisibleEntries(), {}, 0
	for i, tEntry in ipairs(tVisible) do
		if tEntry.strKind == "section" then
			table.insert(tStarts, i)
		end
		if tEntry == self:Focus() then
			nAt = #tStarts
		end
	end
	local nStart = tStarts[(nAt + nBy - 1) % #tStarts + 1]
	local tNext = tVisible[nStart + 1]
	self:SetFocus(tNext.tSection and tNext or tVisible[nStart], true)
end

-- The mouse, or the stick's cursor, takes the focus along. Not while the D-pad has it: the list
-- then scrolls under a cursor at rest.
function ControllerConfig:OnRowEnter(wndHandler, wndControl)
	if self.strBinding or self.fnConfirmed or not self.tEntries or Lib.IsActive() and self.bDpad then
		return
	end
	local tEntry = wndHandler:GetData()
	if type(tEntry) == "table" and tEntry ~= self:Focus() then
		self:SetFocus(tEntry, false)
	end
end

-----------------------------------------------------------------------------------------------
-- The controller
-----------------------------------------------------------------------------------------------

-- Asks for the next button, if the D-pad is to work the window.
function ControllerConfig:WaitForButton()
	if not self.bWaiting and (self:IsMenuOpen() and Lib.IsConnected() or self:IsOpen() and self:DpadWorks()) then
		self.bWaiting = true
		Lib.StartCapture()
	end
end

function ControllerConfig:OnControllerCaptured(strButtons)
	if not self.bWaiting then
		return -- another addon's
	end
	self.bWaiting = false
	if self:IsMenuOpen() then
		self:WaitForButton()
		if strButtons then
			self:OnMenuPad(strButtons)
		end
		return
	end
	if not self:IsOpen() then
		return
	end
	local strAction = self.strBinding
	if strAction then
		self:StopBinding()
	end
	self:WaitForButton()
	if strAction and strButtons then
		self:Bind(strAction, strButtons)
	elseif strAction then
		self:SetMessage("No button was pressed, so nothing has changed.")
	elseif strButtons then
		self:OnPad(strButtons)
	end
end

function ControllerConfig:OnControllerChanged()
	self:UpdateCrosshair()
	if self:IsMenuOpen() then
		self:DrawMenuButtons()
		self:WaitForButton()
	end
	if not self:IsOpen() then
		return
	end
	self:Refresh()
	self:SetMessage(self.strMessage)
	self:WaitForButton()
end

function ControllerConfig:OnPad(strButtons)
	if self.fnConfirmed then
		if strButtons == "A" then
			self:OnConfirmYes()
		elseif strButtons == "B" then
			self:OnConfirmNo()
		end
		return
	end

	local tFocus = self:Focus()
	local bSetting = tFocus.strKind == "setting"
	local strHeld, strWithLayer = string.match(strButtons, "^(%a+)%+(.+)$")
	local bLayer = strHeld == kstrLayer
	local strWay = bLayer and strWithLayer or strButtons
	if strWay == "Up" or strWay == "Down" then
		local nWay = strWay == "Up" and -1 or 1
		if bLayer then
			self:MoveFocus(nWay * knPage)
		else
			self:MoveFocus(nWay, true)
		end
	elseif strWay == "Left" or strWay == "Right" then
		local nWay = strWay == "Left" and -1 or 1
		if bSetting then
			self:StepSetting(tFocus, nWay, bLayer)
		elseif tFocus.strKind == "button" then
			self:SetFocus(self.tFooter[tFocus == self.tFooter[1] and 2 or 1])
		else
			self:MoveSection(nWay)
		end
	elseif strButtons == kstrTabPrev or strButtons == kstrTabNext then
		self:ShowTab(self.strTab == "Bindings" and "Settings" or "Bindings")
	elseif strButtons == kstrCollapse then
		self:OnCollapseAll()
	elseif strButtons == "A" then
		if tFocus.strKind == "section" then
			self:ToggleSection(tFocus)
		elseif tFocus.strKind == "binding" then
			self:StartBinding(tFocus)
		elseif tFocus.strKind == "button" then
			self[tFocus.strHandler](self)
		elseif tFocus.tInfo.strType ~= "number" then
			self:StepSetting(tFocus, 1)
		end
	elseif strButtons == "X" then
		if tFocus.strKind == "binding" and tFocus.strButtons ~= "" then
			self:Bind(tFocus.strAction, "")
		elseif bSetting then
			self:ChangeSetting(tFocus, tFocus.tInfo.default)
		end
	elseif strButtons == "Y" then
		self:OnUndo()
	elseif strButtons == "View" then
		self.bDpad = false
		self.bWaiting = false
		Lib.StopCapture()
		self:Refresh()
		self:SetMessage("The left stick moves the cursor now.")
	elseif strButtons == "B" or strButtons == "Menu" then
		self:OnCloseBtn()
	end
end

function ControllerConfig:OnUseDpad()
	self.bDpad = true
	self:Refresh()
	self:SetMessage(nil)
	self:WaitForButton()
end

-----------------------------------------------------------------------------------------------
-- Bindings
-----------------------------------------------------------------------------------------------

function ControllerConfig:FindBinding(strAction)
	for _, tEntry in ipairs(self.tEntries.Bindings) do
		if tEntry.strKind == "binding" and Same(tEntry.strAction, strAction) then
			return tEntry
		end
	end
end

function ControllerConfig:OnBindBtn(wndHandler, wndControl)
	local tEntry = wndHandler:GetData()
	local bSame = self.strBinding == tEntry.strAction
	if self.strBinding then
		self:CancelBinding()
	end
	if not bSame then
		self:SetFocus(tEntry, false)
		self:StartBinding(tEntry)
	end
end

function ControllerConfig:StartBinding(tEntry)
	if tEntry.strFixed then
		self:SetMessage(nil)
		return
	end
	if not Lib.IsConnected() then
		self:SetMessage("No controller is in use. Connect one, or turn it on in the settings.")
		return
	end
	self.strBinding = tEntry.strAction
	self.nSecondsLeft = knCaptureSeconds
	self.bWaiting = true
	Lib.StartCapture()
	self.timerCountdown:Start()
	self:DrawBinding(tEntry)
	self:SetMessage(string.format("Press the button for %s, alone or with %s held. Wait to leave it as it is.",
		tEntry.strName, ktLayerNames[kstrLayer][Lib.GetFamily()] or (kstrLayer == "LB" and "L1" or "L2")))
	self:DrawFocus()
end

function ControllerConfig:OnCountdown()
	local tEntry = self.strBinding and self:IsOpen() and self:FindBinding(self.strBinding)
	if not tEntry then
		self.timerCountdown:Stop()
		return
	end
	self.nSecondsLeft = math.max(0, self.nSecondsLeft - 1)
	self:DrawBinding(tEntry)
end

function ControllerConfig:StopBinding()
	local tEntry = self:FindBinding(self.strBinding)
	self.strBinding = nil
	self.timerCountdown:Stop()
	self:DrawBinding(tEntry)
	self:SetMessage(nil)
	self:DrawFocus()
end

-- The mouse did something else instead.
function ControllerConfig:CancelBinding()
	if not self.strBinding then
		return
	end
	self:StopBinding()
	self.bWaiting = false
	Lib.StopCapture()
	self:WaitForButton()
end

-- strButtons "" leaves the action without a button.
function ControllerConfig:Bind(strAction, strButtons)
	local tEntry = self:FindBinding(strAction)
	if tEntry.strFixed then
		return
	end
	local strBefore = tEntry.strButtons
	if strButtons == strBefore then
		self:SetMessage(string.format("%s has that button already.", tEntry.strName))
		return
	end
	local bTaken, strLoser = Lib.SetBinding(strAction, strButtons)
	if not bTaken then
		self:SetMessage("The game did not take that button.")
		return
	end
	-- A settings file may name a stun breakout action. It loses nothing: the D-pad stays its own.
	if strLoser and ktBreakout[strLoser] then
		strLoser = nil
	end
	table.insert(self.tUndo, function()
		Lib.SetBinding(strAction, strBefore)
		if strLoser then
			Lib.SetBinding(strLoser, strButtons)
		end
	end)
	self:CheckLater(function()
		for _, tBinding in ipairs(Lib.GetBindings()) do
			if Same(tBinding.strAction, strAction) then
				return tBinding.strButtons == strButtons
			end
		end
		return strButtons == ""
	end)
	local tLoser = strLoser and self:FindBinding(strLoser)
	local strMessage
	if strLoser then
		strMessage = string.format("%s took the button from %s, which has none now.", tEntry.strName,
			tLoser and tLoser.strName or strLoser)
	elseif strButtons == "" then
		strMessage = string.format("%s has no button now.", tEntry.strName)
	else
		strMessage = string.format("%s has its new button.", tEntry.strName)
	end
	self:SetMessage(strMessage)
	self:DrawFocus()
end

-----------------------------------------------------------------------------------------------
-- Settings
-----------------------------------------------------------------------------------------------

function ControllerConfig:OnChoiceBtn(wndHandler, wndControl)
	local tEntry = wndHandler:GetData()
	self:SetFocus(tEntry, false)
	self:StepSetting(tEntry, 1)
end

function ControllerConfig:StepSetting(tEntry, nWay, bBig)
	local tInfo = tEntry.tInfo
	if tInfo.strType == "boolean" then
		self:ChangeSetting(tEntry, not tEntry.value)
	elseif tInfo.strType == "choice" then
		local nAt = 1
		for i, strChoice in ipairs(tInfo.arChoices) do
			if strChoice == tEntry.value then
				nAt = i
			end
		end
		self:ChangeSetting(tEntry, tInfo.arChoices[(nAt + nWay - 1) % #tInfo.arChoices + 1])
	else
		-- To the next whole step, from wherever it is.
		local nSteps = tEntry.value / tEntry.nStep
		nSteps = nWay > 0 and math.floor(nSteps + 0.01) or math.ceil(nSteps - 0.01)
		local nValue = (nSteps + nWay * (bBig and knBigStep or 1)) * tEntry.nStep
		self:ChangeSetting(tEntry, math.max(tInfo.nMin, math.min(tInfo.nMax, nValue)))
	end
end

function ControllerConfig:ChangeSetting(tEntry, value)
	if SameValue(tEntry.value, value) then
		return
	end
	if tEntry.strSetting == "enabled" and value == false then
		self:Ask("The controller will do nothing until you turn it on again here with the mouse. Turn it off?", function()
			self:ApplySetting(tEntry, value)
		end)
		return
	end
	self:ApplySetting(tEntry, value)
end

function ControllerConfig:ApplySetting(tEntry, value)
	local strSetting, before = tEntry.strSetting, tEntry.value
	if not self:SetSettingValue(strSetting, value) then
		self:SetMessage("The game did not take that value.")
		self:DrawSetting(tEntry)
		return
	end
	table.insert(self.tUndo, function()
		self:SetSettingValue(strSetting, before)
	end)
	self:CheckLater(function()
		return SameValue(self:SettingValues()[strSetting], value)
	end)
	tEntry.value = value
	self:DrawSetting(tEntry)
	self:SetMessage(nil)
	self:DrawFocus()
end

-- Dragging gives many values. The client writes its file for each one it is told, so it is told
-- the one the slider comes to rest on.
function ControllerConfig:OnSliderChanged(wndHandler, wndControl, fValue)
	local tEntry = wndHandler:GetData()
	if not tEntry or type(fValue) ~= "number" or SameValue(tEntry.value, fValue) and not self.tSliding then
		return
	end
	if self.tSliding ~= tEntry then
		self:CommitSlider()
		self.tSliding = tEntry
	end
	self.nSliding = math.floor(fValue / tEntry.nStep + 0.5) * tEntry.nStep
	self.nSliding = math.max(tEntry.tInfo.nMin, math.min(tEntry.tInfo.nMax, self.nSliding))
	tEntry.wnd:FindChild("Value"):SetText(self:ValueText(tEntry, self.nSliding))
	self.timerSlider:Stop()
	self.timerSlider:Start()
end

function ControllerConfig:OnSliderRest()
	if self:IsOpen() then
		self:CommitSlider()
	end
end

function ControllerConfig:CommitSlider()
	local tEntry = self.tSliding
	self.tSliding = nil
	self.timerSlider:Stop()
	if tEntry and not SameValue(tEntry.value, self.nSliding) then
		self:ApplySetting(tEntry, self.nSliding)
	end
end

-----------------------------------------------------------------------------------------------
-- Undo, and whether a change was made
-----------------------------------------------------------------------------------------------

function ControllerConfig:OnUndo()
	self:CancelBinding()
	self:CommitSlider()
	local fnUndo = table.remove(self.tUndo)
	if not fnUndo then
		return
	end
	self.tCheck = nil
	fnUndo()
	self:Refresh()
	self:SetMessage("The change is undone.")
	self:DrawFocus()
end

-- The client takes a change the next frame, and drops it when its file cannot be read.
function ControllerConfig:CheckLater(fnIsDone)
	self.tCheck = fnIsDone
	self.timerCheck:Stop()
	self.timerCheck:Start()
end

function ControllerConfig:OnCheckChange()
	local fnIsDone = self.tCheck
	self.tCheck = nil
	if fnIsDone and self:IsOpen() and not fnIsDone() then
		table.remove(self.tUndo)
		self:Refresh()
		self:SetMessage("That change was not made. Openstar.Controller.toml may have a mistake in it: correct it, or restore the defaults.")
	end
end

-----------------------------------------------------------------------------------------------
-- The other buttons
-----------------------------------------------------------------------------------------------

function ControllerConfig:OnTabCheck(wndHandler, wndControl)
	if not self.tEntries or wndHandler ~= wndControl or wndHandler:GetData() == self.strTab then
		return
	end
	self:CancelBinding()
	self:ShowTab(wndHandler:GetData())
end

function ControllerConfig:OnSectionClick(wndHandler, wndControl)
	self:CancelBinding()
	local tSection = wndHandler:GetData()
	self:SetFocus(tSection, false)
	self:ToggleSection(tSection)
end

function ControllerConfig:ToggleSection(tSection)
	self.tCollapsed[tSection.strKey] = not self.tCollapsed[tSection.strKey] or nil
	self:ArrangeList(self.strTab)
	self:DrawFocus()
end

function ControllerConfig:OnCollapseAll()
	self:CancelBinding()
	local bCollapse = not self.bAllCollapsed
	local tFocus = self:Focus()
	for _, tEntry in ipairs(self.tEntries[self.strTab]) do
		if tEntry.strKind == "section" then
			self.tCollapsed[tEntry.strKey] = bCollapse or nil
		end
	end
	self:ArrangeList(self.strTab)
	-- A row that is hidden now leaves the focus to its section.
	self:SetFocus(bCollapse and tFocus.tSection or tFocus, true)
end

function ControllerConfig:Ask(strQuestion, fnConfirmed)
	self:CancelBinding()
	self.fnConfirmed = fnConfirmed
	self.wndMain:FindChild("ConfirmText"):SetText(strQuestion)
	self.wndMain:FindChild("Confirm"):Show(true, true)
	self:DrawFocus()
end

function ControllerConfig:OnConfirmYes()
	local fnConfirmed = self.fnConfirmed
	self:OnConfirmNo()
	if fnConfirmed then
		fnConfirmed()
	end
end

function ControllerConfig:OnConfirmNo()
	self.fnConfirmed = nil
	self.wndMain:FindChild("Confirm"):Show(false, true)
	self:DrawFocus()
end

function ControllerConfig:OnRestoreDefaults()
	self:Ask("This restores every button and every setting, and removes your own comments from Openstar.Controller.toml. Go on?", function()
		self.tUndo, self.tCheck = {}, nil
		Lib.ResetToDefaults()
		for _, tInfo in ipairs(ktOwnSettings) do
			self:SetOwnSetting(tInfo.strName, tInfo.default)
		end
		self:UpdateCrosshair()
		self:Refresh()
		self:SetMessage("The defaults are back.")
		self:DrawFocus()
	end)
end

-----------------------------------------------------------------------------------------------
-- The addon's own settings, beside the client's
-----------------------------------------------------------------------------------------------

function ControllerConfig:SettingValues()
	local tValues = Lib.GetSettings()
	for strSetting, value in pairs(self.tOwn) do
		tValues[strSetting] = value
	end
	return tValues
end

function ControllerConfig:SetSettingValue(strSetting, value)
	if self.tOwn[strSetting] == nil then
		return Lib.SetSetting(strSetting, value)
	end
	local bTaken = self:SetOwnSetting(strSetting, value)
	self:UpdateCrosshair()
	return bTaken
end

-- Whether it was taken: a saved value may be from another version.
function ControllerConfig:SetOwnSetting(strSetting, value)
	for _, tInfo in ipairs(ktOwnSettings) do
		if tInfo.strName == strSetting then
			if tInfo.strType == "number" and type(value) == "number" then
				self.tOwn[strSetting] = math.max(tInfo.nMin, math.min(tInfo.nMax, value))
				return true
			end
			for _, strChoice in ipairs(tInfo.arChoices or {}) do
				if strChoice == value then
					self.tOwn[strSetting] = value
					return true
				end
			end
		end
	end
	return false
end

-----------------------------------------------------------------------------------------------
-- The crosshair
-----------------------------------------------------------------------------------------------

function ControllerConfig:OnUnitEnteredCombat(unit)
	if unit and unit:IsThePlayer() then
		self:UpdateCrosshair()
	end
end

function ControllerConfig:WantsCrosshair()
	local strShow = self.tOwn.crosshair_show
	if self:IsMenuOpen() or strShow == "off" then
		return false
	elseif strShow == "controller" then
		return Lib.IsActive()
	elseif strShow == "combat" then
		local unitPlayer = GameLib.GetPlayerUnit()
		return unitPlayer ~= nil and unitPlayer:IsInCombat()
	end
	return true
end

function ControllerConfig:UpdateCrosshair()
	if not IsWindow(self.wndCrosshair) then
		return
	end
	local bShow = self:WantsCrosshair()
	self.wndCrosshair:Show(bShow, true)
	-- The client finds the unit under it. The first clients with the library cannot.
	if Lib.SetCrosshair then
		if bShow then
			Lib.SetCrosshair(0.5, 0.5 - self.tOwn.crosshair_height)
		else
			Lib.SetCrosshair()
		end
	end
	if bShow then
		local nHeight = 0.5 - self.tOwn.crosshair_height
		self.wndCrosshair:SetAnchorPoints(0.5, nHeight, 0.5, nHeight)
		self:DrawCrosshair(self.wndCrosshair)
	end
end

-- Puts the five bars of wnd round its middle: up, down, left, right and the dot.
function ControllerConfig:DrawCrosshair(wnd)
	local tOwn = self.tOwn
	local nLong, nGap, nWide = tOwn.crosshair_size, tOwn.crosshair_gap, tOwn.crosshair_width
	local nFrom = -math.floor(nWide / 2)
	local nTo = nFrom + nWide
	local nNear, nFar = nGap, nGap + nLong
	local arBars = {
		{ nFrom, nFrom - nFar, nTo, nFrom - nNear },
		{ nFrom, nTo + nNear, nTo, nTo + nFar },
		{ nFrom - nFar, nFrom, nFrom - nNear, nTo },
		{ nTo + nNear, nFrom, nTo + nFar, nTo },
		{ nFrom, nFrom, nTo, nTo },
	}
	for i, tBar in ipairs(arBars) do
		local wndBar = wnd:FindChild("Bar" .. i)
		-- One more on each side for the dark edge.
		wndBar:SetAnchorOffsets(tBar[1] - 1, tBar[2] - 1, tBar[3] + 1, tBar[4] + 1)
		wndBar:FindChild("Fill"):SetBGColor(ktColors[tOwn.crosshair_color])
		wndBar:SetOpacity(tOwn.crosshair_opacity, 100)
		if i == 5 then
			wndBar:Show(tOwn.crosshair_style ~= "cross", true)
		else
			wndBar:Show(tOwn.crosshair_style ~= "dot", true)
		end
	end
end

-----------------------------------------------------------------------------------------------
-- The main menu
-----------------------------------------------------------------------------------------------

function ControllerConfig:OnNewMenuEntry(strName, tParams)
	if type(strName) == "string" and type(tParams) == "table" then
		self.tMenuData[strName] = tParams
	end
end

function ControllerConfig:IsMenuOpen()
	return IsWindow(self.wndMenu) and self.wndMenu:IsShown()
end

-- The tabs that have entries, with those.
function ControllerConfig:BuildMenuTabs()
	local tAll = {}
	-- The game's menu may have been filled before this addon was there to hear it.
	local tStock = Apollo.GetAddon("InterfaceMenuList")
	for _, tSource in ipairs({ tStock and type(tStock.tMenuData) == "table" and tStock.tMenuData or {}, self.tMenuData }) do
		for strName, tParams in pairs(tSource) do
			local strEvent, strAction = tParams[1] or "", tParams[2] or ""
			local strKey = strEvent ~= "" and strEvent or strAction
			if strKey ~= "" then
				tAll[strKey] = { strName = strName, strEvent = strEvent, strKey = strKey, strIcon = tParams[3] or "" }
			end
		end
	end
	tAll.Escape = tAll.Escape or { strName = Apollo.GetString("InterfaceMenu_SystemMenu"), strEvent = "", strKey = "Escape",
		strIcon = "Icon_Windows32_UI_CRB_InterfaceMenu_EscMenu" }
	if Apollo.GetAddon("Keybind") then
		tAll.InterfaceMenu_Keybindings = { strName = Apollo.GetString("CRB_Keybindings"), strEvent = "InterfaceMenu_Keybindings",
			strKey = "InterfaceMenu_Keybindings", strIcon = "Icon_Windows32_UI_CRB_InterfaceMenu_Keybindings" }
	end

	local arTabs = {}
	for _, tPlan in ipairs(ktMenuTabs) do
		local tTab = { strName = tPlan.strName, arEntries = {} }
		for _, strKey in ipairs(tPlan.arEntries) do
			table.insert(tTab.arEntries, tAll[strKey])
			tAll[strKey] = nil
		end
		if #tTab.arEntries > 0 then
			table.insert(arTabs, tTab)
		end
	end
	local tOther = { strName = kstrOtherTab, arEntries = {} }
	for _, tEntry in pairs(tAll) do
		table.insert(tOther.arEntries, tEntry)
	end
	table.sort(tOther.arEntries, function(a, b) return a.strName < b.strName end)
	if #tOther.arEntries > 0 then
		table.insert(arTabs, tOther)
	end
	return arTabs
end

-- It only opens: while the menu has the controller the game does not hear the button, so OnMenuPad closes it.
function ControllerConfig:OpenMenu()
	if not Lib or self:IsMenuOpen() then
		return
	end
	self:OnCloseBtn()
	self.wndMenu = Apollo.LoadForm(self.xmlDoc, "MenuForm", nil, self)
	if not self.wndMenu then
		return
	end
	self.arMenuTabs = self:BuildMenuTabs()
	self.nMenuTab = math.min(self.nMenuTab or 1, #self.arMenuTabs)
	local wndTabs = self.wndMenu:FindChild("Tabs")
	self.nMenuLeft = math.floor((wndTabs:GetWidth() - #self.arMenuTabs * (knMenuTabWidth + 8)) / 2)
	for i, tTab in ipairs(self.arMenuTabs) do
		tTab.wnd = Apollo.LoadForm(self.xmlDoc, "MenuTab", wndTabs, self)
		tTab.wnd:SetData(i)
		tTab.wnd:FindChild("Text"):SetText(tTab.strName)
	end
	self.wndMenu:Invoke()
	self:DrawMenuButtons()
	self:ShowMenuTab(self.nMenuTab)
	self:UpdateCrosshair()
	self:WaitForButton()
end

function ControllerConfig:CloseMenu()
	if self:IsMenuOpen() then
		self.wndMenu:Close()
	end
end

function ControllerConfig:OnMenuClosed(wndHandler, wndControl)
	if wndHandler ~= wndControl or not IsWindow(self.wndMenu) then
		return
	end
	if self.bWaiting then
		Lib.StopCapture()
		self.bWaiting = false
	end
	local wndMenu = self.wndMenu
	self.wndMenu, self.arMenuTabs, self.arMenuRows = nil, nil, nil
	wndMenu:Destroy()
	self:UpdateCrosshair()
	self:WaitForButton() -- the chosen entry may be this addon's own window
end

function ControllerConfig:DrawMenuButtons()
	local function Picture(strButton)
		local arSprites = Lib.IsConnected() and Lib.GetSprites(strButton)
		return arSprites and arSprites[1] or nil
	end
	SetPicture(self.wndMenu:FindChild("PrevIcon"), Picture(kstrTabPrev))
	SetPicture(self.wndMenu:FindChild("NextIcon"), Picture(kstrTabNext))
	local wndHints = self.wndMenu:FindChild("Hints")
	wndHints:DestroyChildren()
	for _, tHint in ipairs({ { "A", "Open" }, { "B", "Close" } }) do
		local strSprite = Picture(tHint[1])
		if strSprite then
			local wndHint = Apollo.LoadForm(self.xmlDoc, "Hint", wndHints, self)
			SetPicture(wndHint:FindChild("Icon"), strSprite)
			wndHint:FindChild("Text"):SetText(tHint[2])
			wndHint:SetAnchorOffsets(0, 0, 28 + Apollo.GetTextWidth(kstrHintFont, tHint[2]) + 16, 0)
		end
	end
	wndHints:ArrangeChildrenHorz(Window.CodeEnumArrangeOrigin.RightOrBottom)
end

function ControllerConfig:ShowMenuTab(nTab)
	self.nMenuTab = nTab
	for i, tTab in ipairs(self.arMenuTabs) do
		local nLeft, bChosen = self.nMenuLeft + (i - 1) * (knMenuTabWidth + 8), i == nTab
		tTab.wnd:FindChild("Blue"):Show(not bChosen, true)
		tTab.wnd:FindChild("Gold"):Show(bChosen, true)
		-- The chosen one is larger and stands out of the band.
		if bChosen then
			tTab.wnd:SetAnchorOffsets(nLeft - 4, 2, nLeft + knMenuTabWidth + 4, 46)
		else
			tTab.wnd:SetAnchorOffsets(nLeft, 9, nLeft + knMenuTabWidth, 43)
		end
	end

	local wndList = self.wndMenu:FindChild("List")
	for _, wndRow in ipairs(self.arMenuRows or {}) do
		wndRow:Destroy()
	end
	self.arMenuRows = {}
	local nLeft = -math.floor(self.wndMenu:FindChild("Tabs"):GetWidth() / 2) + self.nMenuLeft + (nTab - 1) * (knMenuTabWidth + 8) - 30
	wndList:SetAnchorOffsets(nLeft, 128, nLeft + 280, 128 + 40 + knMenuRows * knMenuRowHeight)
	for i, tEntry in ipairs(self.arMenuTabs[nTab].arEntries) do
		local wndRow = Apollo.LoadForm(self.xmlDoc, "MenuRow", wndList, self)
		wndRow:SetData(i)
		wndRow:FindChild("Text"):SetText(tEntry.strName)
		SetPicture(wndRow:FindChild("Icon"), tEntry.strIcon ~= "" and tEntry.strIcon or nil)
		self.arMenuRows[i] = wndRow
	end
	self.nMenuFirst = 1
	self:ChooseMenuRow(math.min(self.tMenuRow[self.arMenuTabs[nTab].strName] or 1, #self.arMenuRows))
end

-- A list too long for the screen moves under its tab, with an arrow where there is more.
function ControllerConfig:ChooseMenuRow(nRow)
	local tTab, nCount = self.arMenuTabs[self.nMenuTab], #self.arMenuRows
	self.tMenuRow[tTab.strName] = nRow
	self.nMenuFirst = math.max(nRow - knMenuRows + 1, math.min(nRow, self.nMenuFirst))
	for i, wndRow in ipairs(self.arMenuRows) do
		local nAt, bChosen = i - self.nMenuFirst, i == nRow
		local nTop = (nCount > knMenuRows and 20 or 0) + nAt * knMenuRowHeight
		wndRow:SetAnchorOffsets(0, nTop, 280, nTop + knMenuRowHeight)
		wndRow:Show(nAt >= 0 and nAt < knMenuRows, true)
		wndRow:FindChild("Gold"):Show(bChosen, true)
		wndRow:FindChild("Text"):SetTextColor(bChosen and "white" or "UI_TextHoloBodyHighlight")
		wndRow:FindChild("Pointer"):Show(bChosen, true)
	end
	self.wndMenu:FindChild("More1"):Show(self.nMenuFirst > 1, true)
	self.wndMenu:FindChild("More2"):Show(self.nMenuFirst + knMenuRows <= nCount, true)
	local tEntry = tTab.arEntries[nRow]
	self.wndMenu:FindChild("About"):SetText(ktMenuAbout[tEntry.strKey] or string.format("Opens %s.", tEntry.strName))
end

function ControllerConfig:OnMenuPad(strButtons)
	local nRow, nCount = self.tMenuRow[self.arMenuTabs[self.nMenuTab].strName], #self.arMenuRows
	local strWithLayer = string.match(strButtons, "^" .. kstrLayer .. "%+(.+)$")
	if strButtons == "Up" then
		self:ChooseMenuRow((nRow - 2) % nCount + 1)
	elseif strButtons == "Down" then
		self:ChooseMenuRow(nRow % nCount + 1)
	elseif strWithLayer == "Up" then
		self:ChooseMenuRow(math.max(1, nRow - knPage))
	elseif strWithLayer == "Down" then
		self:ChooseMenuRow(math.min(nCount, nRow + knPage))
	elseif strButtons == "Left" or strButtons == kstrTabPrev then
		self:ShowMenuTab((self.nMenuTab - 2) % #self.arMenuTabs + 1)
	elseif strButtons == "Right" or strButtons == kstrTabNext then
		self:ShowMenuTab(self.nMenuTab % #self.arMenuTabs + 1)
	elseif strButtons == "A" then
		self:OpenMenuEntry(nRow)
	elseif strButtons == "B" or strButtons == "Menu" or strButtons == self:MenuButtons() then
		self:CloseMenu()
	end
end

-- The buttons that open the menu close it as well.
function ControllerConfig:MenuButtons()
	for _, tBinding in ipairs(Lib.GetBindings()) do
		if Same(tBinding.strAction, kstrMenuAction) then
			return tBinding.strButtons
		end
	end
end

function ControllerConfig:OnMenuTabClick(wndHandler, wndControl)
	if self:IsMenuOpen() and wndHandler:GetData() ~= self.nMenuTab then
		self:ShowMenuTab(wndHandler:GetData())
	end
end

-- A list that the D-pad moves under a cursor at rest is not to be chosen from by it.
function ControllerConfig:OnMenuRowEnter(wndHandler, wndControl)
	if self:IsMenuOpen() and not Lib.IsActive() then
		self:ChooseMenuRow(wndHandler:GetData())
	end
end

function ControllerConfig:OnMenuRowClick(wndHandler, wndControl)
	if self:IsMenuOpen() then
		self:OpenMenuEntry(wndHandler:GetData())
	end
end

-- The menu goes first: the window that comes may want the controller, or the cursor.
function ControllerConfig:OpenMenuEntry(nRow)
	local tEntry = self.arMenuTabs[self.nMenuTab].arEntries[nRow]
	self:CloseMenu()
	if tEntry.strEvent ~= "" then
		Event_FireGenericEvent(tEntry.strEvent)
	elseif tEntry.strKey == "Store" then
		GameLib.OpenStore()
	else
		InvokeOptionsScreen()
	end
end

local ControllerConfigInst = ControllerConfig:new()
ControllerConfigInst:Init()
