using System;
using System.IO;
using System.ComponentModel;
using System.Runtime.InteropServices;

public static class VesperIcon {
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern IntPtr BeginUpdateResource(string path, bool deleteExisting);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern bool UpdateResource(IntPtr h, IntPtr type, IntPtr id, ushort lang, byte[] data, uint length);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern bool EndUpdateResource(IntPtr h, bool discard);
    static void Put(IntPtr h,int type,int id,byte[] data) {
        if(!UpdateResource(h,(IntPtr)type,(IntPtr)id,0,data,(uint)data.Length))
            throw new Win32Exception(Marshal.GetLastWin32Error());
    }
    public static void Embed(string path,string icon) {
        byte[] b=File.ReadAllBytes(icon);
        int n=BitConverter.ToUInt16(b,4);
        if(n==0 || BitConverter.ToUInt32(b,0)!=65536 || b.Length<6+n*16)
            throw new InvalidDataException("Invalid ICO");
        byte[] group=new byte[6+n*14];
        Array.Copy(b,group,6);
        var h=BeginUpdateResource(path,false);
        if(h==IntPtr.Zero)throw new Win32Exception(Marshal.GetLastWin32Error());
        try {
            for(int i=0;i<n;i++) {
                int src=6+i*16,dest=6+i*14;
                var data=new byte[BitConverter.ToInt32(b,src+8)];
                Array.Copy(b,BitConverter.ToInt32(b,src+12),data,0,data.Length);
                Put(h,3,i+1,data);
                Array.Copy(b,src,group,dest,12);
                Array.Copy(BitConverter.GetBytes((ushort)(i+1)),0,group,dest+12,2);
            }
            Put(h,14,1,group);
        } catch { EndUpdateResource(h,true);throw; }
        if(!EndUpdateResource(h,false))throw new Win32Exception(Marshal.GetLastWin32Error());
    }
}
