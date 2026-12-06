public class Documents
{
    public byte[] SignData(byte[] data) => data;

    public byte[] Use(Documents documents, byte[] data) => documents.SignData(data);
}
