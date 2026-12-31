using System.IO.Compression;

namespace Meridian.Core;


public static class AppIconArt
{
    /// A shape on a 100 by 100 grid, in the ink or, for the one part that stands out, the accent.
    private abstract record Shape(bool Accent);
    private sealed record Box(double X, double Y, double W, double H, double Stroke = 0, bool Accent = false) : Shape(Accent);
    private sealed record Ring(double X, double Y, double R, double Stroke) : Shape(false);
    private sealed record Disc(double X, double Y, double R) : Shape(true);
    private sealed record Line((double X, double Y)[] Points, double Width, bool Accent = false) : Shape(Accent);
    private sealed record Arc(double X, double Y, double R, double From, double To, double Width) : Shape(false);
    private sealed record LeftHalf(double X, double Y, double R) : Shape(true);

    // The same marks as mac/Sources/Meridian/AppIconArt.swift; change both.
    private static Shape[] Glyph(AppIconStyle style) => style switch
    {
        // Three lanes, the middle one short: a board, and an M.
        AppIconStyle.Columns => new Shape[] { new Box(10, 14, 22, 72), new Box(39, 14, 22, 40, Accent: true), new Box(68, 14, 22, 72) },
        AppIconStyle.Roadmap => new Shape[] { new Box(8, 16, 46, 18), new Box(28, 41, 50, 18, Accent: true), new Box(52, 66, 40, 18) },
        AppIconStyle.Checkmark => new Shape[] { new Box(16, 20, 64, 64, 10), new Line(new[] { (34.0, 48.0), (49.0, 63.0), (88.0, 18.0) }, 13, true) },
        AppIconStyle.Stack => new Shape[] { new Box(26, 14, 48, 10), new Box(18, 32, 64, 10), new Box(10, 50, 80, 36, Accent: true) },
        AppIconStyle.Cycle => new Shape[] { new Arc(50, 50, 34, -20, 250, 12), new Disc(50 + 34 * Math.Cos(Math.PI * -55 / 180), 50 + 34 * Math.Sin(Math.PI * -55 / 180), 11) },
        AppIconStyle.Forward => new Shape[]
        {
            new Line(new[] { (20.0, 20.0), (48.0, 50.0), (20.0, 80.0) }, 13),
            new Line(new[] { (52.0, 20.0), (80.0, 50.0), (52.0, 80.0) }, 13, true),
        },
        AppIconStyle.Modules => new Shape[] { new Box(12, 12, 34, 34), new Box(54, 12, 34, 34), new Box(12, 54, 34, 34), new Box(54, 54, 34, 34, Accent: true) },
        AppIconStyle.Progress => new Shape[] { new Ring(50, 50, 36, 11), new LeftHalf(50, 50, 22) },
        AppIconStyle.Checklist => new Shape[]
        {
            new Box(10, 14, 16, 16), new Box(38, 15, 52, 14),
            new Box(10, 42, 16, 16), new Box(38, 43, 40, 14),
            new Box(10, 70, 16, 16, Accent: true), new Box(38, 71, 52, 14, Accent: true),
        },
        _ => new Shape[] { new Ring(50, 50, 36, 11), new Disc(50, 50, 16) },
    };

    /// Corner radius of every bar and square on the grid.
    private const double Corner = 3;

    private static double RoundBox(double px, double py, double x, double y, double w, double h, double r)
    {
        var cx = x + w / 2;
        var cy = y + h / 2;
        var qx = Math.Abs(px - cx) - (w / 2 - r);
        var qy = Math.Abs(py - cy) - (h / 2 - r);
        var outside = Math.Sqrt(Math.Pow(Math.Max(qx, 0), 2) + Math.Pow(Math.Max(qy, 0), 2));
        return outside + Math.Min(Math.Max(qx, qy), 0) - r;
    }

    private static double Segment(double px, double py, (double X, double Y) a, (double X, double Y) b)
    {
        var dx = b.X - a.X;
        var dy = b.Y - a.Y;
        var t = Math.Clamp(((px - a.X) * dx + (py - a.Y) * dy) / (dx * dx + dy * dy), 0, 1);
        return Math.Sqrt(Math.Pow(px - a.X - t * dx, 2) + Math.Pow(py - a.Y - t * dy, 2));
    }

    private static double Distance(Shape shape, double x, double y) => shape switch
    {
        Box box when box.Stroke > 0 => Math.Abs(RoundBox(x, y, box.X, box.Y, box.W, box.H, Corner)) - box.Stroke / 2,
        Box box => RoundBox(x, y, box.X, box.Y, box.W, box.H, Corner),
        Ring ring => Math.Abs(Radius(x - ring.X, y - ring.Y) - ring.R) - ring.Stroke / 2,
        Disc disc => Radius(x - disc.X, y - disc.Y) - disc.R,
        Line line => Enumerable.Range(0, line.Points.Length - 1).Min(index => Segment(x, y, line.Points[index], line.Points[index + 1])) - line.Width / 2,
        Arc arc => ArcDistance(arc, x, y) - arc.Width / 2,
        LeftHalf half => Math.Max(Radius(x - half.X, y - half.Y) - half.R, x - half.X),
        _ => double.MaxValue,
    };

    private static double Radius(double dx, double dy) => Math.Sqrt(dx * dx + dy * dy);

    private static double ArcDistance(Arc arc, double x, double y)
    {
        var angle = Math.Atan2(y - arc.Y, x - arc.X) * 180 / Math.PI;
        var from = arc.From;
        var relative = ((angle - from) % 360 + 360) % 360;
        if (relative <= arc.To - from) return Math.Abs(Math.Sqrt(Math.Pow(x - arc.X, 2) + Math.Pow(y - arc.Y, 2)) - arc.R);
        (double, double) End(double degrees) => (arc.X + arc.R * Math.Cos(degrees * Math.PI / 180), arc.Y + arc.R * Math.Sin(degrees * Math.PI / 180));
        var (ax, ay) = End(arc.From);
        var (bx, by) = End(arc.To);
        return Math.Min(Math.Sqrt(Math.Pow(x - ax, 2) + Math.Pow(y - ay, 2)), Math.Sqrt(Math.Pow(x - bx, 2) + Math.Pow(y - by, 2)));
    }

    /// A flat tile in the app's slate with a thin edge, BGRA. The accent is the app's teal.
    public static byte[] Render(AppIconStyle style, AppIconLook look, int size, double margin = 0.04)
    {
        var (fill, edge, ink, accent) = look == AppIconLook.Dark
            ? (0x192837, 0x415569, 0xF1F5F8, 0x45C2B6)
            : (0xF1F5F8, 0xCBD6DF, 0x192837, 0x00766E);
        var shapes = Glyph(style);
        var pixels = new byte[size * size * 4];
        var tile = size * (1 - 2 * margin);
        var origin = size * margin;
        var radius = tile * 0.12;
        var line = Math.Max(1, tile * 0.012);
        var glyphSide = tile * 0.6;
        var glyphOrigin = origin + (tile - glyphSide) / 2;
        var gridPerPixel = 100 / glyphSide;
        var color = new double[3];
        void Paint(int rgb, double coverage)
        {
            for (var channel = 0; channel < 3; channel++) color[channel] += ((rgb >> (8 * channel) & 0xFF) - color[channel]) * coverage;
        }
        for (var row = 0; row < size; row++)
        {
            for (var column = 0; column < size; column++)
            {
                var px = column + 0.5;
                var py = row + 0.5;
                var tileDistance = RoundBox(px, py, origin, origin, tile, tile, radius);
                var tileCoverage = Math.Clamp(0.5 - tileDistance, 0, 1);
                if (tileCoverage <= 0) continue;
                Paint(edge, 1);
                Paint(fill, Math.Clamp(0.5 - (tileDistance + line), 0, 1));
                foreach (var shape in shapes)
                {
                    var distance = Distance(shape, (px - glyphOrigin) * gridPerPixel, (py - glyphOrigin) * gridPerPixel);
                    Paint(shape.Accent ? accent : ink, Math.Clamp(0.5 - distance / gridPerPixel, 0, 1));
                }
                var index = (row * size + column) * 4;
                for (var channel = 0; channel < 3; channel++) pixels[index + channel] = (byte)Math.Round(color[channel]);
                pixels[index + 3] = (byte)Math.Round(tileCoverage * 255);
            }
        }
        return pixels;
    }

    public static byte[] Png(byte[] bgra, int size)
    {
        using var output = new MemoryStream();
        output.Write(new byte[] { 137, 80, 78, 71, 13, 10, 26, 10 });
        var header = new byte[13];
        WriteBigEndian(header, 0, (uint)size);
        WriteBigEndian(header, 4, (uint)size);
        header[8] = 8;
        header[9] = 6;
        Chunk(output, "IHDR", header);
        using var raw = new MemoryStream();
        using (var zlib = new ZLibStream(raw, CompressionLevel.Optimal, leaveOpen: true))
        {
            var line = new byte[size * 4 + 1];
            for (var row = 0; row < size; row++)
            {
                line[0] = 0;
                for (var column = 0; column < size; column++)
                {
                    var from = (row * size + column) * 4;
                    var to = 1 + column * 4;
                    line[to] = bgra[from + 2];
                    line[to + 1] = bgra[from + 1];
                    line[to + 2] = bgra[from];
                    line[to + 3] = bgra[from + 3];
                }
                zlib.Write(line);
            }
        }
        Chunk(output, "IDAT", raw.ToArray());
        Chunk(output, "IEND", Array.Empty<byte>());
        return output.ToArray();
    }

    public static string FileName(AppIconStyle style, AppIconLook look) =>
        $"{AppSettings.RawValue(style)}-{AppSettings.RawValue(look)}.ico";

    /// Writes the icon file once, and again when the one there is older than this program and so may be an
    /// earlier drawing. Uses a unique temporary file so concurrent processes cannot race on a shared .tmp path.
    public static string EnsureIconFile(string folder, AppIconStyle style, AppIconLook look)
    {
        Directory.CreateDirectory(folder);
        var name = FileName(style, look);
        var file = Path.Combine(folder, name);
        if (File.Exists(file) && File.GetLastWriteTimeUtc(file) >= Installed()) return file;

        var temp = Path.Combine(folder, $"{name}.{Guid.NewGuid():N}.tmp");
        try
        {
            File.WriteAllBytes(temp, Ico(style, look));
            try
            {
                File.Move(temp, file, overwrite: true);
            }
            catch (Exception error) when (error is IOException or UnauthorizedAccessException && File.Exists(file))
            {
                // Another writer published the icon concurrently.
            }
        }
        finally
        {
            try
            {
                if (File.Exists(temp)) File.Delete(temp);
            }
            catch (IOException)
            {
            }
            catch (UnauthorizedAccessException)
            {
            }
        }
        return file;
    }

    private static DateTime Installed() =>
        Environment.ProcessPath is { } program ? File.GetLastWriteTimeUtc(program) : DateTime.MinValue;

    public static byte[] Ico(AppIconStyle style, AppIconLook look)
    {
        int[] sizes = { 16, 20, 24, 32, 40, 48, 64, 256 };
        var images = sizes.Select(size => Png(Render(style, look, size, size <= 32 ? 0.0 : 0.04), size)).ToList();
        using var output = new MemoryStream();
        using var writer = new BinaryWriter(output);
        writer.Write((ushort)0);
        writer.Write((ushort)1);
        writer.Write((ushort)sizes.Length);
        var offset = 6 + 16 * sizes.Length;
        for (var index = 0; index < sizes.Length; index++)
        {
            writer.Write((byte)(sizes[index] >= 256 ? 0 : sizes[index]));
            writer.Write((byte)(sizes[index] >= 256 ? 0 : sizes[index]));
            writer.Write((byte)0);
            writer.Write((byte)0);
            writer.Write((ushort)1);
            writer.Write((ushort)32);
            writer.Write((uint)images[index].Length);
            writer.Write((uint)offset);
            offset += images[index].Length;
        }
        foreach (var image in images) writer.Write(image);
        writer.Flush();
        return output.ToArray();
    }

    private static void Chunk(Stream output, string type, byte[] data)
    {
        var length = new byte[4];
        WriteBigEndian(length, 0, (uint)data.Length);
        output.Write(length);
        var typeBytes = System.Text.Encoding.ASCII.GetBytes(type);
        output.Write(typeBytes);
        output.Write(data);
        var crc = new byte[4];
        WriteBigEndian(crc, 0, Crc(typeBytes, data));
        output.Write(crc);
    }

    private static void WriteBigEndian(byte[] buffer, int at, uint value)
    {
        buffer[at] = (byte)(value >> 24);
        buffer[at + 1] = (byte)(value >> 16);
        buffer[at + 2] = (byte)(value >> 8);
        buffer[at + 3] = (byte)value;
    }

    private static readonly uint[] CrcTable = Enumerable.Range(0, 256).Select(n =>
    {
        var c = (uint)n;
        for (var k = 0; k < 8; k++) c = (c & 1) != 0 ? 0xEDB88320 ^ (c >> 1) : c >> 1;
        return c;
    }).ToArray();

    private static uint Crc(byte[] type, byte[] data)
    {
        var c = 0xFFFFFFFF;
        foreach (var b in type.Concat(data)) c = CrcTable[(c ^ b) & 0xFF] ^ (c >> 8);
        return c ^ 0xFFFFFFFF;
    }
}
