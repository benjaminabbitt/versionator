package emit

import (
	"embed"
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
	"time"

	"github.com/cbroglie/mustache"

	"github.com/benjaminabbitt/versionator/internal/plugin"
	"github.com/benjaminabbitt/versionator/internal/vcs"
	"github.com/benjaminabbitt/versionator/internal/version"
)

//go:embed templates/*
var templateFS embed.FS

// Format represents a supported output format
type Format string

const (
	FormatPython    Format = "python"
	FormatJSON      Format = "json"
	FormatYAML      Format = "yaml"
	FormatGo        Format = "go"
	FormatC         Format = "c"
	FormatCHeader   Format = "c-header"
	FormatCPP       Format = "cpp"
	FormatCPPHeader Format = "cpp-header"
	FormatJS        Format = "js"
	FormatTS        Format = "ts"
	FormatJava      Format = "java"
	FormatKotlin    Format = "kotlin"
	FormatCSharp    Format = "csharp"
	FormatPHP       Format = "php"
	FormatSwift     Format = "swift"
	FormatRuby      Format = "ruby"
	FormatRust      Format = "rust"
	FormatRustStamp Format = "rust-stamp"
	FormatDart      Format = "dart"
)

// templateFiles maps formats to their template file names
// Files use double extensions (e.g., .tmpl.py) for IDE syntax highlighting support
var templateFiles = map[Format]string{
	FormatPython:    "templates/python.tmpl",
	FormatJSON:      "templates/json.tmpl",
	FormatYAML:      "templates/yaml.tmpl",
	FormatGo:        "templates/go.tmpl",
	FormatC:         "templates/c.tmpl",
	FormatCHeader:   "templates/c-header.tmpl",
	FormatCPP:       "templates/cpp.tmpl",
	FormatCPPHeader: "templates/cpp-header.tmpl",
	FormatJS:        "templates/js.tmpl",
	FormatTS:        "templates/ts.tmpl",
	FormatJava:      "templates/java.tmpl",
	FormatKotlin:    "templates/kotlin.tmpl",
	FormatCSharp:    "templates/csharp.tmpl",
	FormatPHP:       "templates/php.tmpl",
	FormatSwift:     "templates/swift.tmpl",
	FormatRuby:      "templates/ruby.tmpl",
	FormatRust:      "templates/rust.tmpl",
	FormatRustStamp: "templates/rust-stamp.tmpl",
	FormatDart:      "templates/dart.tmpl",
}

// TemplateData holds the data passed to templates
type TemplateData struct {
	// Version components
	Major           string // Major version number (e.g., "1")
	Minor           string // Minor version number (e.g., "2")
	Patch           string // Patch version number (e.g., "3")
	Revision        string // Revision number for 4-component versions (e.g., "4"), empty if not set
	MajorMinorPatch string // Core version: Major.Minor.Patch[.Revision] (e.g., "1.2.3" or "1.2.3.4")
	MajorMinor      string // Major.Minor (e.g., "1.2")
	Prefix          string // Version prefix (e.g., "v")

	// Rendered pre-release (from template config, dash-separated items)
	PreRelease         string // Rendered pre-release (e.g., "alpha-5")
	PreReleaseWithDash string // With leading dash (e.g., "-alpha-5")
	PreReleaseLabel    string // Just the label part (e.g., "alpha" from "alpha.5")
	PreReleaseNumber   string // Just the number part (e.g., "5" from "alpha.5")

	// Rendered metadata (from template config, dot-separated items)
	Metadata         string // Rendered metadata (e.g., "20241211103045.4846bcd2e133")
	MetadataWithPlus string // With leading plus (e.g., "+20241211103045.4846bcd2e133")

	// VCS/Git info
	Hash               string // Full commit hash (40 chars for git)
	ShortHash          string // Short commit hash (7 chars)
	MediumHash         string // Medium commit hash (12 chars)
	BranchName         string // Current branch name (e.g., "feature/foo")
	EscapedBranchName  string // Branch name with slashes replaced (e.g., "feature-foo")
	CommitsSinceTag    string // Commits since last tag (e.g., "12")
	BuildNumber        string // Alias for CommitsSinceTag (GitVersion compatibility)
	BuildNumberPadded  string // Padded commits since tag, 4 digits (e.g., "0012")
	UncommittedChanges string // Count of uncommitted changes (e.g., "3")
	Dirty              string // "dirty" if uncommitted changes > 0, empty otherwise
	VersionSourceHash  string // Hash of the commit the last tag points to

	// AtTag is true only when HEAD is exactly the release tag of this version
	// (Prefix + MajorMinorPatch + PreReleaseWithDash, the default release tag),
	// whether or not the working tree is dirty: a template that must tell a
	// clean release from a dirty build combines it with Dirty. False at any
	// other commit, with no tags, and outside a repository.
	AtTag bool
	// TagName is the tag at HEAD: the release tag when AtTag, else the most
	// recent semver tag when it is at HEAD (a tag that does not match the
	// version), else empty.
	TagName string

	// Commit author info
	CommitAuthor      string // Name of the commit author
	CommitAuthorEmail string // Email of the commit author

	// Commit timestamps (all in UTC)
	CommitDate        string // ISO 8601 format: 2024-01-15T10:30:00Z
	CommitDateCompact string // Compact format: 20240115103045 (YYYYMMDDHHmmss)
	CommitDateShort   string // Date only: 2024-01-15
	CommitYear        string // Year: 2024
	CommitMonth       string // Month: 01 (zero-padded)
	CommitDay         string // Day: 15 (zero-padded)

	// Build timestamps (all in UTC)
	BuildDateTimeUTC     string // ISO 8601 format: 2024-01-15T10:30:00Z
	BuildDateTimeCompact string // Compact format: 20240115103045 (YYYYMMDDHHmmss)
	BuildDateUTC         string // Date only: 2024-01-15
	BuildYear            string // Year: 2024
	BuildMonth           string // Month: 01 (zero-padded)
	BuildDay             string // Day: 15 (zero-padded)
	// BuildDateTimeISOBasic is ISO 8601 basic format with its T: 20240115T103045
	BuildDateTimeISOBasic string

	// DateTimeDirty is the dot-prefixed compact build datetime when the
	// working tree has uncommitted changes, empty when clean. Intended as a
	// drop-in for the legacy ".dirty" suffix in prerelease templates: it
	// preserves the dirty-or-not signal but pins each dirty build to the
	// moment it was produced, so two dirty builds of the same commit do not
	// collide on version strings.
	// Example clean:  ""
	// Example dirty:  ".20240115103045"
	DateTimeDirty string

	// Custom holds arbitrary key-value pairs from config and --set flags
	Custom map[string]string

	// PluginVariables holds plugin-specific template variables (e.g., GitShortHash, ShaShortHash from git plugin)
	PluginVariables map[string]string
}

// SupportedFormats returns a list of supported format names
func SupportedFormats() []string {
	return []string{
		string(FormatPython),
		string(FormatJSON),
		string(FormatYAML),
		string(FormatGo),
		string(FormatC),
		string(FormatCHeader),
		string(FormatCPP),
		string(FormatCPPHeader),
		string(FormatJS),
		string(FormatTS),
		string(FormatJava),
		string(FormatKotlin),
		string(FormatCSharp),
		string(FormatPHP),
		string(FormatSwift),
		string(FormatRuby),
		string(FormatRust),
		string(FormatRustStamp),
		string(FormatDart),
	}
}

// IsValidFormat checks if the given format is supported
func IsValidFormat(format string) bool {
	_, ok := templateFiles[Format(format)]
	return ok
}

// getTemplate loads a template from the embedded filesystem
func getTemplate(format Format) (string, error) {
	filename, ok := templateFiles[format]
	if !ok {
		return "", fmt.Errorf("unsupported format: %s", format)
	}

	content, err := templateFS.ReadFile(filename)
	if err != nil {
		return "", fmt.Errorf("failed to read template %s: %w", filename, err)
	}

	return string(content), nil
}

// Render generates the version output for the given format
func Render(format Format, version string) (string, error) {
	tmplStr, err := getTemplate(format)
	if err != nil {
		return "", err
	}

	return RenderTemplate(tmplStr, version)
}

// dirtyFlag returns "dirty" if uncommittedChanges > 0, empty string otherwise
func dirtyFlag(uncommittedChanges int) string {
	if uncommittedChanges > 0 {
		return "dirty"
	}
	return ""
}

// dateTimeDirtyFlag returns "." + compactDateTime when the tree is dirty,
// empty string when clean. Concentrates the compose-with-dot pattern in one
// place so callers don't have to coordinate the separator with the value.
func dateTimeDirtyFlag(uncommittedChanges int, compactDateTime string) string {
	if uncommittedChanges > 0 {
		return "." + compactDateTime
	}
	return ""
}

// formatPreReleaseNumber formats the pre-release number as string, empty if -1
func formatPreReleaseNumber(n int) string {
	if n < 0 {
		return ""
	}
	return strconv.Itoa(n)
}

// VCSInfo holds all VCS-related information
type VCSInfo struct {
	Identifier         string
	IdentifierShort    string // 7 chars
	IdentifierMedium   string // 12 chars
	BranchName         string
	CommitDate         time.Time
	CommitsSinceTag    int
	UncommittedChanges int
	VersionSourceHash  string
	CommitAuthor       string
	CommitAuthorEmail  string
}

// formattedVCSFields holds pre-formatted VCS fields for template rendering
type formattedVCSFields struct {
	CommitsSinceTag    string
	BuildNumberPadded  string
	UncommittedChanges string
	Dirty              string
	CommitDate         string
	CommitDateCompact  string
	CommitDateShort    string
	CommitYear         string
	CommitMonth        string
	CommitDay          string
}

// formatVCSFields converts VCSInfo to formatted string fields for templates
func formatVCSFields(info VCSInfo) formattedVCSFields {
	f := formattedVCSFields{
		UncommittedChanges: strconv.Itoa(info.UncommittedChanges),
		Dirty:              dirtyFlag(info.UncommittedChanges),
	}

	// Format commits since tag
	if info.CommitsSinceTag >= 0 {
		f.CommitsSinceTag = strconv.Itoa(info.CommitsSinceTag)
		f.BuildNumberPadded = fmt.Sprintf("%04d", info.CommitsSinceTag)
	}

	// Format commit date fields
	if !info.CommitDate.IsZero() {
		f.CommitDate = info.CommitDate.Format(time.RFC3339)
		f.CommitDateCompact = info.CommitDate.Format("20060102150405")
		f.CommitDateShort = info.CommitDate.Format("2006-01-02")
		f.CommitYear = info.CommitDate.Format("2006")
		f.CommitMonth = info.CommitDate.Format("01")
		f.CommitDay = info.CommitDate.Format("02")
	}

	return f
}

// formattedBuildTime holds pre-formatted build time fields for template rendering
type formattedBuildTime struct {
	DateTime    string
	DateCompact string
	ISOBasic    string
	DateOnly    string
	Year        string
	Month       string
	Day         string
}

// formatBuildTime creates formatted build time fields from current UTC time
func formatBuildTime() formattedBuildTime {
	now := time.Now().UTC()
	return formattedBuildTime{
		DateTime:    now.Format(time.RFC3339),
		DateCompact: now.Format("20060102150405"),
		ISOBasic:    now.Format("20060102T150405"),
		DateOnly:    now.Format("2006-01-02"),
		Year:        now.Format("2006"),
		Month:       now.Format("01"),
		Day:         now.Format("02"),
	}
}

// getVCSInfo retrieves all VCS information sequentially
// Returns empty/zero values if not in a VCS repository
func getVCSInfo() VCSInfo {
	info := VCSInfo{CommitsSinceTag: -1} // -1 indicates no tags

	activeVCS := vcs.GetActiveVCS()
	if activeVCS == nil {
		return info
	}

	// Get identifiers (all from same commit, but different lengths)
	if id, err := activeVCS.GetVCSIdentifier(40); err == nil {
		info.Identifier = id
		info.IdentifierShort = id[:min(7, len(id))]
		info.IdentifierMedium = id[:min(12, len(id))]
	}

	// Get branch name
	if branch, err := activeVCS.GetBranchName(); err == nil {
		info.BranchName = branch
	}

	// Get commit date
	if date, err := activeVCS.GetCommitDate(); err == nil {
		info.CommitDate = date
	}

	// Get commits since tag (this also gives us VersionSourceHash via cached TagInfo)
	if count, err := activeVCS.GetCommitsSinceTag(); err == nil {
		info.CommitsSinceTag = count
	}

	// Get version source hash (uses same cached TagInfo)
	if hash, err := activeVCS.GetLastTagCommit(); err == nil {
		info.VersionSourceHash = hash
	}

	// Get uncommitted changes count
	if count, err := activeVCS.GetUncommittedChanges(); err == nil {
		info.UncommittedChanges = count
	}

	// Get commit author info
	if author, err := activeVCS.GetCommitAuthor(); err == nil {
		info.CommitAuthor = author
	}
	if email, err := activeVCS.GetCommitAuthorEmail(); err == nil {
		info.CommitAuthorEmail = email
	}

	return info
}

// RenderTemplate renders a custom Mustache template with the given version
func RenderTemplate(tmplStr string, versionStr string) (string, error) {
	// Parse the version
	sv := version.Parse(versionStr)

	// Get VCS information and format fields
	vcsInfo := getVCSInfo()
	vcsFields := formatVCSFields(vcsInfo)
	buildTime := formatBuildTime()

	data := TemplateData{
		// Version components
		Major:           sv.MajorString(),
		Minor:           sv.MinorString(),
		Patch:           sv.PatchString(),
		MajorMinorPatch: sv.String(),
		MajorMinor:      sv.MajorMinor(),
		Prefix:          sv.Prefix,

		// Pre-release components (from parsed version)
		PreReleaseLabel:  sv.PreReleaseLabel(),
		PreReleaseNumber: formatPreReleaseNumber(sv.PreReleaseNumber()),

		// VCS/Git info
		Hash:               vcsInfo.Identifier,
		ShortHash:          vcsInfo.IdentifierShort,
		MediumHash:         vcsInfo.IdentifierMedium,
		BranchName:         vcsInfo.BranchName,
		EscapedBranchName:  version.EscapedBranchName(vcsInfo.BranchName),
		CommitsSinceTag:    vcsFields.CommitsSinceTag,
		BuildNumber:        vcsFields.CommitsSinceTag,
		BuildNumberPadded:  vcsFields.BuildNumberPadded,
		UncommittedChanges: vcsFields.UncommittedChanges,
		Dirty:              vcsFields.Dirty,
		VersionSourceHash:  vcsInfo.VersionSourceHash,

		// Commit author info
		CommitAuthor:      vcsInfo.CommitAuthor,
		CommitAuthorEmail: vcsInfo.CommitAuthorEmail,

		// Commit timestamps
		CommitDate:        vcsFields.CommitDate,
		CommitDateCompact: vcsFields.CommitDateCompact,
		CommitDateShort:   vcsFields.CommitDateShort,
		CommitYear:        vcsFields.CommitYear,
		CommitMonth:       vcsFields.CommitMonth,
		CommitDay:         vcsFields.CommitDay,

		// Build timestamps
		BuildDateTimeUTC:      buildTime.DateTime,
		BuildDateTimeCompact:  buildTime.DateCompact,
		BuildDateTimeISOBasic: buildTime.ISOBasic,
		BuildDateUTC:          buildTime.DateOnly,
		BuildYear:             buildTime.Year,
		BuildMonth:            buildTime.Month,
		BuildDay:              buildTime.Day,

		DateTimeDirty: dateTimeDirtyFlag(vcsInfo.UncommittedChanges, buildTime.DateCompact),
	}

	result, err := mustache.Render(tmplStr, data)
	if err != nil {
		return "", fmt.Errorf("failed to render template: %w", err)
	}

	return result, nil
}

// ValidateOutputPath checks if an output file path is valid
// Returns an error if:
// - The path is empty
// - The path points to an existing directory
// - The parent directory doesn't exist and can't be determined
func ValidateOutputPath(filepath string) error {
	if filepath == "" {
		return errors.New(ErrOutputPathEmpty)
	}

	// Check if path points to an existing directory
	info, err := os.Stat(filepath)
	if err == nil {
		if info.IsDir() {
			return fmt.Errorf("output path '%s' %s", filepath, ErrOutputPathIsDirectory)
		}
		// File exists and is a file - that's OK (will be overwritten)
		return nil
	}

	// File doesn't exist - check if parent directory exists
	if !os.IsNotExist(err) {
		return fmt.Errorf("cannot access path '%s': %w", filepath, err)
	}

	// Check parent directory
	dir := filepath[:len(filepath)-len(filepath[strings.LastIndex(filepath, "/")+1:])]
	if dir == "" {
		dir = "."
	}
	if strings.Contains(filepath, "/") || strings.Contains(filepath, "\\") {
		// Has a directory component - check if parent exists
		parentInfo, parentErr := os.Stat(dir)
		if parentErr != nil {
			if os.IsNotExist(parentErr) {
				return fmt.Errorf("parent directory '%s' %s", dir, ErrParentDirNotExist)
			}
			return fmt.Errorf("cannot access parent directory '%s': %w", dir, parentErr)
		}
		if !parentInfo.IsDir() {
			return fmt.Errorf("parent path '%s' %s", dir, ErrParentNotDirectory)
		}
	}

	return nil
}

// WriteToFile writes the rendered output to a file
// Validates the path before writing
func WriteToFile(content, filepath string) error {
	if err := ValidateOutputPath(filepath); err != nil {
		return err
	}
	if err := os.WriteFile(filepath, []byte(content), FilePermission); err != nil {
		return fmt.Errorf("failed to write file %s: %w", filepath, err)
	}
	return nil
}

// EmitToFile renders and writes the version to a file
func EmitToFile(format Format, version, filepath string) error {
	content, err := Render(format, version)
	if err != nil {
		return fmt.Errorf("failed to render version for %s: %w", format, err)
	}
	return WriteToFile(content, filepath)
}

// EmitTemplateToFile renders a custom template and writes to a file
func EmitTemplateToFile(tmplStr, version, filepath string) error {
	content, err := RenderTemplate(tmplStr, version)
	if err != nil {
		return err
	}
	return WriteToFile(content, filepath)
}

// GetEmbeddedTemplate returns the embedded template content for a given format.
// This is useful for users who want to see the default template for customization.
func GetEmbeddedTemplate(format Format) (string, error) {
	return getTemplate(format)
}

// BuildTemplateDataFromVersion creates TemplateData from Version
// This allows rendering templates directly from VERSION data
func BuildTemplateDataFromVersion(v *version.Version) TemplateData {
	// Get VCS information and format fields
	vcsInfo := getVCSInfo()
	vcsFields := formatVCSFields(vcsInfo)
	buildTime := formatBuildTime()

	return TemplateData{
		// Version components
		Major:           strconv.Itoa(v.Major),
		Minor:           strconv.Itoa(v.Minor),
		Patch:           strconv.Itoa(v.Patch),
		Revision:        v.RevisionString(),
		MajorMinorPatch: v.CoreVersion(),
		MajorMinor:      fmt.Sprintf("%d.%d", v.Major, v.Minor),
		Prefix:          v.Prefix,

		// Pre-release components
		PreReleaseLabel:  v.PreReleaseLabel(),
		PreReleaseNumber: formatPreReleaseNumber(v.PreReleaseNumber()),

		// VCS/Git info
		Hash:               vcsInfo.Identifier,
		ShortHash:          vcsInfo.IdentifierShort,
		MediumHash:         vcsInfo.IdentifierMedium,
		BranchName:         vcsInfo.BranchName,
		EscapedBranchName:  version.EscapedBranchName(vcsInfo.BranchName),
		CommitsSinceTag:    vcsFields.CommitsSinceTag,
		BuildNumber:        vcsFields.CommitsSinceTag,
		BuildNumberPadded:  vcsFields.BuildNumberPadded,
		UncommittedChanges: vcsFields.UncommittedChanges,
		Dirty:              vcsFields.Dirty,
		VersionSourceHash:  vcsInfo.VersionSourceHash,

		// Commit author info
		CommitAuthor:      vcsInfo.CommitAuthor,
		CommitAuthorEmail: vcsInfo.CommitAuthorEmail,

		// Commit timestamps
		CommitDate:        vcsFields.CommitDate,
		CommitDateCompact: vcsFields.CommitDateCompact,
		CommitDateShort:   vcsFields.CommitDateShort,
		CommitYear:        vcsFields.CommitYear,
		CommitMonth:       vcsFields.CommitMonth,
		CommitDay:         vcsFields.CommitDay,

		// Build timestamps
		BuildDateTimeUTC:      buildTime.DateTime,
		BuildDateTimeCompact:  buildTime.DateCompact,
		BuildDateTimeISOBasic: buildTime.ISOBasic,
		BuildDateUTC:          buildTime.DateOnly,
		BuildYear:             buildTime.Year,
		BuildMonth:            buildTime.Month,
		BuildDay:              buildTime.Day,

		DateTimeDirty: dateTimeDirtyFlag(vcsInfo.UncommittedChanges, buildTime.DateCompact),
	}
}

// DefaultPrefix is the prefix a release tag takes when none is configured.
const DefaultPrefix = "v"

// ReleaseTag is the tag a release of the version creates under the default
// tag template: the prefix (DefaultPrefix when empty), the core version and
// the pre-release with its dash.
func ReleaseTag(prefix, core, preReleaseWithDash string) string {
	if prefix == "" {
		prefix = DefaultPrefix
	}
	return prefix + core + preReleaseWithDash
}

// SetTagState fills AtTag and TagName of data (the builders leave them unset:
// asking costs tag lookups, which only the commands that render templates
// for the user pay): AtTag when the release tag
// names HEAD's commit (lightweight or annotated), TagName the tag at HEAD.
// Outside a repository, with no tags, or at any other commit they stay false
// and empty.
func SetTagState(data *TemplateData, releaseTag string) {
	data.AtTag, data.TagName = false, ""
	activeVCS := vcs.GetActiveVCS()
	if activeVCS == nil {
		return
	}
	head, err := activeVCS.GetVCSIdentifier(40)
	if err != nil {
		return
	}
	if exists, err := activeVCS.TagExists(releaseTag); err == nil && exists {
		if at, err := activeVCS.GetTagCommit(releaseTag); err == nil && at == head {
			data.AtTag, data.TagName = true, releaseTag
			return
		}
	}
	// Not the release tag: name the semver tag that is at HEAD, if any.
	if n, err := activeVCS.GetCommitsSinceTag(); err == nil && n == 0 {
		if last, err := activeVCS.GetLastTag(); err == nil {
			data.TagName = last
		}
	}
}

// RenderTemplateWithData renders a Mustache template with TemplateData
func RenderTemplateWithData(tmplStr string, data TemplateData) (string, error) {
	// Convert to map to support custom variables
	dataMap := templateDataToMap(data)
	result, err := mustache.Render(tmplStr, dataMap)
	if err != nil {
		return "", fmt.Errorf("failed to render template: %w", err)
	}
	return result, nil
}

// templateDataToMap converts TemplateData to a map for Mustache rendering
// This allows custom variables to be used alongside built-in variables
func templateDataToMap(data TemplateData) map[string]interface{} {
	m := map[string]interface{}{
		// Version components
		"Major":           data.Major,
		"Minor":           data.Minor,
		"Patch":           data.Patch,
		"MajorMinorPatch": data.MajorMinorPatch,
		"MajorMinor":      data.MajorMinor,
		"Prefix":          data.Prefix,

		// Pre-release
		"PreRelease":         data.PreRelease,
		"PreReleaseWithDash": data.PreReleaseWithDash,
		"PreReleaseLabel":    data.PreReleaseLabel,
		"PreReleaseNumber":   data.PreReleaseNumber,

		// Metadata
		"Metadata":         data.Metadata,
		"MetadataWithPlus": data.MetadataWithPlus,

		// VCS/Git info
		"Hash":               data.Hash,
		"ShortHash":          data.ShortHash,
		"MediumHash":         data.MediumHash,
		"BranchName":         data.BranchName,
		"EscapedBranchName":  data.EscapedBranchName,
		"CommitsSinceTag":    data.CommitsSinceTag,
		"BuildNumber":        data.BuildNumber,
		"BuildNumberPadded":  data.BuildNumberPadded,
		"UncommittedChanges": data.UncommittedChanges,
		"Dirty":              data.Dirty,
		"VersionSourceHash":  data.VersionSourceHash,
		"TagName":            data.TagName,
		"AtTag":              data.AtTag,

		// Commit author
		"CommitAuthor":      data.CommitAuthor,
		"CommitUser":        data.CommitAuthor, // Alias for CommitAuthor
		"CommitAuthorEmail": data.CommitAuthorEmail,
		"CommitUserEmail":   data.CommitAuthorEmail, // Alias for CommitAuthorEmail

		// Commit timestamps
		"CommitDate":            data.CommitDate,
		"CommitDateTime":        data.CommitDate, // Alias for CommitDate
		"CommitDateCompact":     data.CommitDateCompact,
		"CommitDateTimeCompact": data.CommitDateCompact, // Alias for CommitDateCompact
		"CommitDateShort":       data.CommitDateShort,
		"CommitYear":            data.CommitYear,
		"CommitMonth":           data.CommitMonth,
		"CommitDay":             data.CommitDay,

		// Build timestamps
		"BuildDateTimeUTC":      data.BuildDateTimeUTC,
		"BuildDateTimeCompact":  data.BuildDateTimeCompact,
		"BuildDateTimeISOBasic": data.BuildDateTimeISOBasic,
		"BuildDateUTC":          data.BuildDateUTC,
		"BuildYear":             data.BuildYear,
		"BuildMonth":            data.BuildMonth,
		"BuildDay":              data.BuildDay,

		"DateTimeDirty": data.DateTimeDirty,
	}

	// Merge custom variables (they can override built-ins if desired)
	for k, v := range data.Custom {
		m[k] = v
	}

	// Merge plugin-provided variables
	// Pass ShortHash as context so plugins can create prefixed variants
	pluginVars := plugin.GetAllTemplateVariables(map[string]string{
		"ShortHash":  data.ShortHash,
		"MediumHash": data.MediumHash,
		"Hash":       data.Hash,
	})
	for k, v := range pluginVars {
		m[k] = v
	}

	// Also merge any explicitly set plugin variables from the data struct
	for k, v := range data.PluginVariables {
		m[k] = v
	}

	return m
}

// RenderTemplateList renders a list of template strings and joins with separator
func RenderTemplateList(templates []string, data TemplateData, sep string) string {
	var parts []string
	for _, tmpl := range templates {
		result, err := RenderTemplateWithData(tmpl, data)
		if err == nil {
			part := strings.TrimSpace(result)
			if part != "" {
				parts = append(parts, part)
			}
		}
	}
	return strings.Join(parts, sep)
}

// MergeCustomVars merges additional custom variables into TemplateData
// Command-line values override config values
func MergeCustomVars(data *TemplateData, extraVars map[string]string) {
	if data.Custom == nil {
		data.Custom = make(map[string]string)
	}
	for k, v := range extraVars {
		data.Custom[k] = v
	}
}

// BuildCompleteTemplateData builds TemplateData with PreRelease and Metadata populated
// prereleaseTemplate: Mustache template for PreRelease (use DASHES as separators)
// metadataTemplate: Mustache template for Metadata (use DOTS as separators)
func BuildCompleteTemplateData(v *version.Version, prereleaseTemplate, metadataTemplate string) TemplateData {
	// Build base template data
	data := BuildTemplateDataFromVersion(v)

	// Render PreRelease from template
	// IMPORTANT: The template should use DASHES (-) to separate identifiers per SemVer 2.0.0
	if prereleaseTemplate != "" {
		prerelease, err := RenderTemplateWithData(prereleaseTemplate, data)
		if err == nil {
			prerelease = strings.TrimSpace(prerelease)
			data.PreRelease = prerelease
			if prerelease != "" {
				data.PreReleaseWithDash = "-" + prerelease
			}
		}
	} else if v.PreRelease != "" {
		// No template configured: the VERSION file holds the value (stable
		// pre-release). Without this, {{PreRelease}} renders empty for a
		// version the file already describes as "1.2.3-alpha.1".
		data.PreRelease = v.PreRelease
		data.PreReleaseWithDash = "-" + v.PreRelease
	}

	// Render Metadata from template
	// IMPORTANT: The template should use DOTS (.) to separate identifiers per SemVer 2.0.0
	if metadataTemplate != "" {
		metadata, err := RenderTemplateWithData(metadataTemplate, data)
		if err == nil {
			metadata = strings.TrimSpace(metadata)
			data.Metadata = metadata
			if metadata != "" {
				data.MetadataWithPlus = "+" + metadata
			}
		}
	} else if v.BuildMetadata != "" {
		// As above: stable metadata lives in the VERSION file.
		data.Metadata = v.BuildMetadata
		data.MetadataWithPlus = "+" + v.BuildMetadata
	}

	return data
}

// TemplateDataToStringMap converts TemplateData to map[string]string for use with mode package
func TemplateDataToStringMap(data TemplateData) map[string]string {
	m := map[string]string{
		// Version components
		"Major":           data.Major,
		"Minor":           data.Minor,
		"Patch":           data.Patch,
		"MajorMinorPatch": data.MajorMinorPatch,
		"MajorMinor":      data.MajorMinor,
		"Prefix":          data.Prefix,

		// Pre-release
		"PreRelease":         data.PreRelease,
		"PreReleaseWithDash": data.PreReleaseWithDash,
		"PreReleaseLabel":    data.PreReleaseLabel,
		"PreReleaseNumber":   data.PreReleaseNumber,

		// Metadata
		"Metadata":         data.Metadata,
		"MetadataWithPlus": data.MetadataWithPlus,

		// VCS/Git info
		"Hash":               data.Hash,
		"ShortHash":          data.ShortHash,
		"MediumHash":         data.MediumHash,
		"BranchName":         data.BranchName,
		"EscapedBranchName":  data.EscapedBranchName,
		"CommitsSinceTag":    data.CommitsSinceTag,
		"BuildNumber":        data.BuildNumber,
		"BuildNumberPadded":  data.BuildNumberPadded,
		"UncommittedChanges": data.UncommittedChanges,
		"Dirty":              data.Dirty,
		"VersionSourceHash":  data.VersionSourceHash,
		"TagName":            data.TagName,
		"AtTag":              strconv.FormatBool(data.AtTag),

		// Commit author
		"CommitAuthor":      data.CommitAuthor,
		"CommitAuthorEmail": data.CommitAuthorEmail,

		// Commit timestamps
		"CommitDate":        data.CommitDate,
		"CommitDateCompact": data.CommitDateCompact,
		"CommitDateShort":   data.CommitDateShort,
		"CommitYear":        data.CommitYear,
		"CommitMonth":       data.CommitMonth,
		"CommitDay":         data.CommitDay,

		// Build timestamps
		"BuildDateTimeUTC":      data.BuildDateTimeUTC,
		"BuildDateTimeCompact":  data.BuildDateTimeCompact,
		"BuildDateTimeISOBasic": data.BuildDateTimeISOBasic,
		"BuildDateUTC":          data.BuildDateUTC,
		"BuildYear":             data.BuildYear,
		"BuildMonth":            data.BuildMonth,
		"BuildDay":              data.BuildDay,

		"DateTimeDirty": data.DateTimeDirty,
	}

	// Merge custom variables
	for k, v := range data.Custom {
		m[k] = v
	}

	// Merge plugin variables
	for k, v := range data.PluginVariables {
		m[k] = v
	}

	return m
}
