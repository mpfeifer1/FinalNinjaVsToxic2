package com.nitrome.game
{
   import flash.events.MouseEvent;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol121")]
   public class MiniclipLogo extends SimpleButton
   {
      
      public function MiniclipLogo()
      {
         super();
         addEventListener(MouseEvent.CLICK,this.onClick,false,0,true);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         navigateToURL(new URLRequest("http://www.miniclip.com"),"_blank");
      }
   }
}

