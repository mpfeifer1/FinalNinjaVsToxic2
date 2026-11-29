package com.nitrome.game
{
   import flash.events.MouseEvent;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   
   public class NitromeButton extends SimpleButton
   {
      
      public function NitromeButton()
      {
         super();
         addEventListener(MouseEvent.CLICK,this.onClick,false,0,true);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         navigateToURL(new URLRequest("http://www.nitrome.com"),"_blank");
      }
   }
}

