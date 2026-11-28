package cmd

import (
	"bytes"
	"os"
	"os/exec"
	"regexp"
	"testing"

	"github.com/spf13/pflag"

	"github.com/benjaminabbitt/versionator/internal/vcs"
	gitVCS "github.com/benjaminabbitt/versionator/internal/vcs/git"
)

// =============================================================================
// {{AtTag}}, {{TagName}} and the rust-stamp format
// AtTag: HEAD is exactly the tag <prefix><version> (the release's own tag),
// whatever the working tree's state; TagName: the tag at HEAD, else empty.
// =============================================================================

const atTagProbe = "[{{AtTag}}|{{TagName}}]"

// stampRepo makes a scratch git repository (no network) holding VERSION 1.2.3
// and a .versionator.yaml, and returns a function running git in it.
func stampRepo(t *testing.T, configYAML string) func(args ...string) {
	t.Helper()
	dir := t.TempDir()
	orig, _ := os.Getwd()
	t.Cleanup(func() { _ = os.Chdir(orig) })
	if err := os.Chdir(dir); err != nil {
		t.Fatalf("chdir: %v", err)
	}
	vcs.UnregisterVCS("git")
	vcs.RegisterVCS(gitVCS.NewGitVCSDefault())

	_ = os.WriteFile("VERSION", []byte("1.2.3\n"), 0644)
	_ = os.WriteFile(".versionator.yaml", []byte(configYAML), 0644)
	_ = os.WriteFile("tracked.txt", []byte("one\n"), 0644)
	git := func(args ...string) {
		t.Helper()
		c := exec.Command("git", append([]string{"-c", "user.name=T", "-c", "user.email=t@example.com"}, args...)...)
		c.Env = append(os.Environ(), "GIT_CONFIG_GLOBAL=/dev/null", "GIT_CONFIG_SYSTEM=/dev/null")
		if out, err := c.CombinedOutput(); err != nil {
			t.Fatalf("git %v: %v: %s", args, err, out)
		}
	}
	git("init", "-q")
	git("add", ".")
	git("commit", "-q", "-m", "seed")
	return git
}

const stampConfig = "prefix: \"v\"\nprerelease:\n  enabled: false\nmetadata:\n  enabled: false\ndirty:\n  ignoreUntracked: true\n"

// resetEmitFlags undoes the flags cobra keeps between Execute calls.
func resetEmitFlags(t *testing.T) {
	t.Helper()
	reset := func(f *pflag.Flag) {
		if s, ok := f.Value.(pflag.SliceValue); ok {
			_ = s.Replace(nil)
		} else {
			_ = f.Value.Set(f.DefValue)
		}
		f.Changed = false
	}
	emitCmd.Flags().VisitAll(reset)
	rootCmd.PersistentFlags().VisitAll(reset)
	rootCmd.SetOut(nil)
	rootCmd.SetArgs(nil)
	vcs.SetIgnoreUntracked(false)
}

func runEmitArgs(t *testing.T, args ...string) string {
	t.Helper()
	var buf bytes.Buffer
	rootCmd.SetOut(&buf)
	rootCmd.SetArgs(append([]string{"output", "emit"}, args...))
	defer resetEmitFlags(t) // cobra keeps flag values between Execute calls
	if err := rootCmd.Execute(); err != nil {
		t.Fatalf("output emit %v: %v", args, err)
	}
	return buf.String()
}

func stampOf(t *testing.T) string {
	t.Helper()
	return runEmitArgs(t, "rust-stamp", "--prefix")
}

var (
	stampTagged = regexp.MustCompile(`(?m)^pub const STAMP: &str = "v1\.2\.3";$`)
	stampClean  = regexp.MustCompile(`(?m)^pub const STAMP: &str = "v1\.2\.3-[0-9a-f]{7}";$`)
	stampDirty  = regexp.MustCompile(`(?m)^pub const STAMP: &str = "v1\.2\.3-[0-9a-f]{7}-[0-9]{8}T[0-9]{6}";$`)
)

func expectStamp(t *testing.T, got string, want *regexp.Regexp) {
	t.Helper()
	if !want.MatchString(got) {
		t.Errorf("stamp %q does not match %s", got, want)
	}
}

func TestAtTag_TaggedClean_IsTrueAndStampIsBare(t *testing.T) {
	git := stampRepo(t, stampConfig)
	git("tag", "v1.2.3")

	if got := runEmitArgs(t, "-t", atTagProbe); got != "[true|v1.2.3]" {
		t.Errorf("got %q", got)
	}
	expectStamp(t, stampOf(t), stampTagged)
}

func TestAtTag_AnnotatedTag_IsTrue(t *testing.T) {
	git := stampRepo(t, stampConfig)
	git("tag", "-a", "v1.2.3", "-m", "release")

	if got := runEmitArgs(t, "-t", atTagProbe); got != "[true|v1.2.3]" {
		t.Errorf("got %q", got)
	}
}

func TestAtTag_TaggedDirty_StaysTrueAndStampCarriesHashAndTime(t *testing.T) {
	git := stampRepo(t, stampConfig)
	git("tag", "v1.2.3")
	_ = os.WriteFile("tracked.txt", []byte("two\n"), 0644)

	if got := runEmitArgs(t, "-t", atTagProbe); got != "[true|v1.2.3]" {
		t.Errorf("a dirty tree at the tag is still AtTag, got %q", got)
	}
	expectStamp(t, stampOf(t), stampDirty)
}

func TestAtTag_OneCommitPastTheTag_IsFalse(t *testing.T) {
	git := stampRepo(t, stampConfig)
	git("tag", "v1.2.3")
	_ = os.WriteFile("tracked.txt", []byte("two\n"), 0644)
	git("commit", "-q", "-am", "next")

	if got := runEmitArgs(t, "-t", atTagProbe); got != "[false|]" {
		t.Errorf("got %q", got)
	}
	expectStamp(t, stampOf(t), stampClean)
}

func TestAtTag_NonMatchingTagAtHead_IsFalseButNamed(t *testing.T) {
	git := stampRepo(t, stampConfig)
	git("tag", "v9.9.9")

	if got := runEmitArgs(t, "-t", atTagProbe); got != "[false|v9.9.9]" {
		t.Errorf("got %q", got)
	}
	expectStamp(t, stampOf(t), stampClean)
}

func TestAtTag_NoTags_IsFalse(t *testing.T) {
	stampRepo(t, stampConfig)

	if got := runEmitArgs(t, "-t", atTagProbe); got != "[false|]" {
		t.Errorf("got %q", got)
	}
	expectStamp(t, stampOf(t), stampClean)
}

func TestAtTag_UntrackedFileOnly_IsCleanWhenUntrackedIgnored(t *testing.T) {
	git := stampRepo(t, stampConfig)
	git("tag", "v1.2.3")
	_ = os.WriteFile("scratch.txt", []byte("untracked\n"), 0644)

	if got := runEmitArgs(t, "-t", atTagProbe); got != "[true|v1.2.3]" {
		t.Errorf("got %q", got)
	}
	expectStamp(t, stampOf(t), stampTagged)
}

func TestAtTag_UntrackedFileOnly_IsDirtyByDefault(t *testing.T) {
	git := stampRepo(t, "prefix: \"v\"\nprerelease:\n  enabled: false\nmetadata:\n  enabled: false\n")
	git("tag", "v1.2.3")
	_ = os.WriteFile("scratch.txt", []byte("untracked\n"), 0644)

	expectStamp(t, stampOf(t), stampDirty)
}

func TestEmit_SetFlag_RepeatableAndRendered(t *testing.T) {
	stampRepo(t, stampConfig)

	got := runEmitArgs(t, "-t", "{{AppName}}-{{Channel}}", "--set", "AppName=My App", "--set", "Channel=beta")
	if got != "My App-beta" {
		t.Errorf("got %q", got)
	}
}

func TestAtTag_OutputVersionCommand_RendersIt(t *testing.T) {
	git := stampRepo(t, stampConfig)
	git("tag", "v1.2.3")

	var buf bytes.Buffer
	rootCmd.SetOut(&buf)
	rootCmd.SetArgs([]string{"output", "version", "-t", atTagProbe})
	defer resetEmitFlags(t)
	if err := rootCmd.Execute(); err != nil {
		t.Fatal(err)
	}
	if got := buf.String(); got != "[true|v1.2.3]\n" {
		t.Errorf("got %q", got)
	}
}
