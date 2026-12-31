using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using Meridian.Core;

namespace Meridian.App;

/// A project's theme: a light or dark sidebar, one of the named colors, and how strong it is.
public static class ThemeEditor
{
    public static FrameworkElement Build(MainWindow shell, Project project)
    {
        var draft = project with { ThemeColors = project.ThemeColors.ToList() };
        var modes = new List<(ThemeMode Mode, ToggleButton Button)>();
        var colors = new ContentControl { IsTabStop = false };
        var strength = new Slider { Minimum = 0, Maximum = 100, StepFrequency = 5, Value = draft.ThemeIntensity }.Id("theme-intensity");
        AutomationProperties.SetName(strength, L10n.Get("ThemeEditor_IntensityTip"));

        void Render()
        {
            foreach (var (mode, button) in modes) button.IsChecked = draft.ThemeMode == mode;
            colors.Content = Ui.Row(8, NoColor(), ProjectSettingsDialog.Swatches(SpaceTheme.PickedColor(draft), token => Show(SpaceTheme.WithColor(draft, token))));
            strength.Header = draft.ThemeIntensity == 0
                ? L10n.Get("ThemeEditor_TintOff")
                : L10n.Format("ThemeEditor_TintPercent", L10n.Number(draft.ThemeIntensity));
            strength.Value = draft.ThemeIntensity;
        }

        void Show(Project changed)
        {
            draft = changed;
            Render();
            shell.Model.PreviewTheme(draft with { });
        }

        Button NoColor()
        {
            var square = new Border
            {
                Width = 22,
                Height = 22,
                CornerRadius = new CornerRadius(3),
                BorderBrush = draft.ThemeIntensity == 0 ? Ui.TextPrimary : Ui.TextTertiary,
                BorderThickness = new Thickness(draft.ThemeIntensity == 0 ? 2 : 1),
            };
            var button = new Button { Content = square, Padding = new Thickness(0), Background = Ui.Transparent, BorderThickness = new Thickness(0), MinWidth = 0 }
                .Tip(L10n.Get("ThemeEditor_NoColorTip")).Id("theme-no-color");
            button.Click += (_, _) => Show(draft with { ThemeIntensity = 0 });
            return button;
        }

        var tabs = Ui.Row(4);
        foreach (var (mode, title, tip) in new[]
        {
            (ThemeMode.Auto, L10n.Get("Opt_Appearance_System"), L10n.Get("ThemeEditor_ModeAutoTip")),
            (ThemeMode.Light, L10n.Get("Opt_Appearance_Light"), L10n.Get("ThemeEditor_ModeLightTip")),
            (ThemeMode.Dark, L10n.Get("Opt_Appearance_Dark"), L10n.Get("ThemeEditor_ModeDarkTip")),
        })
        {
            var button = new ToggleButton { Content = title }.Tip(tip).Id($"theme-mode-{mode.ToString().ToLowerInvariant()}");
            button.Click += (_, _) => Show(draft with { ThemeMode = mode });
            modes.Add((mode, button));
            tabs.Children.Add(button);
        }

        strength.ValueChanged += (_, e) =>
        {
            var value = (long)Math.Round(e.NewValue);
            if (value != draft.ThemeIntensity) Show(draft with { ThemeIntensity = value });
        };

        Render();
        var root = Ui.Column(12, tabs, colors, strength).Id("theme-editor", L10n.Get("ThemeEditor_AccessibleName"));
        root.Padding = new Thickness(12);
        return root;
    }
}
