package com.nitrome.accounts
{
   import flash.display.Loader;
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.net.URLRequest;
   
   public class TickerIcon extends MovieClip
   {
      
      private var _url:String;
      
      public var isPresent:Boolean;
      
      private var _imgLoader:Loader;
      
      public function TickerIcon(param1:String)
      {
         super();
         this._url = param1;
         addEventListener(Event.ADDED_TO_STAGE,this.onAdded);
      }
      
      private function onAdded(param1:Event) : void
      {
         removeEventListener(Event.ADDED_TO_STAGE,this.onAdded);
         addEventListener(Event.REMOVED_FROM_STAGE,this.onRemove);
         this._imgLoader = new Loader();
         this._imgLoader.load(new URLRequest(this._url));
         addChild(this._imgLoader);
      }
      
      private function onRemove(param1:Event) : void
      {
         removeEventListener(Event.REMOVED_FROM_STAGE,this.onRemove);
         removeChild(this._imgLoader);
         this._imgLoader = null;
      }
   }
}

